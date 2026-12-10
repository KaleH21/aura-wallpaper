use crate::error::{Error, Result};
use crate::media::{self, MediaInfo};
use image::{ImageReader, Limits};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

const MAX_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const PAGE_SIZE: u32 = 48;

pub struct Library {
    db: Mutex<Connection>,
    media_work: Mutex<()>,
    variant_work: Mutex<()>,
    preview_work: Mutex<()>,
    root: PathBuf,
    tools: PathBuf,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Wallpaper {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub category: Option<String>,
    pub thumbnail_path: String,
    pub width: u32,
    pub height: u32,
    pub fps: Option<f64>,
    pub duration: Option<f64>,
    pub file_size: u64,
    pub favorite: bool,
    pub author: Option<String>,
    pub license: Option<String>,
    pub source_url: Option<String>,
    pub description: String,
    pub tags: String,
    #[serde(skip)]
    pub file_path: PathBuf,
}

const PROJECTION: &str = "SELECT w.id,w.name,w.type,c.slug,w.thumbnail_path,w.width,w.height,
 w.fps,w.duration,w.file_size,EXISTS(SELECT 1 FROM favorites f WHERE f.wallpaper_id=w.id),
 w.author,w.license,w.source_url,w.description,
 COALESCE((SELECT group_concat(t.name, ', ') FROM tags t JOIN wallpaper_tags wt ON wt.tag_id=t.id
 WHERE wt.wallpaper_id=w.id),''),
 w.file_path FROM wallpapers w LEFT JOIN categories c ON c.id=w.category_id";

fn wallpaper(row: &rusqlite::Row<'_>) -> rusqlite::Result<Wallpaper> {
    Ok(Wallpaper {
        id: row.get(0)?,
        name: row.get(1)?,
        kind: row.get(2)?,
        category: row.get(3)?,
        thumbnail_path: row.get(4)?,
        width: row.get(5)?,
        height: row.get(6)?,
        fps: row.get(7)?,
        duration: row.get(8)?,
        file_size: row.get(9)?,
        favorite: row.get(10)?,
        author: row.get(11)?,
        license: row.get(12)?,
        source_url: row.get(13)?,
        description: row.get(14)?,
        tags: row.get(15)?,
        file_path: PathBuf::from(row.get::<_, String>(16)?),
    })
}

fn migrate(db: &mut Connection) -> Result<()> {
    db.pragma_update(None, "foreign_keys", "ON")?;
    let version: i32 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
    const MIGRATIONS: &[&str] = &[
        include_str!("../migrations/001_initial.sql"),
        include_str!("../migrations/002_download_speed.sql"),
        include_str!("../migrations/003_music.sql"),
        include_str!("../migrations/004_youtube_links.sql"),
    ];
    let version = usize::try_from(version).map_err(|_| Error::Internal)?;
    if version > MIGRATIONS.len() {
        return Err(Error::Internal);
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(version) {
        let tx = db.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", index + 1)?;
        tx.commit()?;
    }
    Ok(())
}

impl Library {
    pub fn open(root: PathBuf, tools: PathBuf) -> Result<Self> {
        for directory in ["media", "thumbs", "variants", "previews", "music-covers"] {
            fs::create_dir_all(root.join(directory))?;
        }
        let mut db = Connection::open(root.join("library.sqlite3"))?;
        migrate(&mut db)?;
        Ok(Self {
            db: Mutex::new(db),
            media_work: Mutex::new(()),
            variant_work: Mutex::new(()),
            preview_work: Mutex::new(()),
            root,
            tools,
        })
    }

    pub fn connection(&self) -> Result<MutexGuard<'_, Connection>> {
        self.db.lock().map_err(|_| Error::Internal)
    }

    pub fn list(
        &self,
        query: &str,
        filter: &str,
        category: &str,
        page: u32,
        sort: &str,
    ) -> Result<Vec<Wallpaper>> {
        if query.len() > 256 || category.len() > 32 {
            return Err(Error::InvalidInput);
        }
        let order = match sort {
            "name" => "w.name COLLATE NOCASE,w.id",
            "recent" => "last_used DESC,w.id DESC",
            _ => "w.id DESC",
        };
        let sql = format!("{PROJECTION} AND 1=1");
        let sql = sql.replace(" FROM wallpapers w", ",
          (SELECT MAX(h.id) FROM wallpaper_history h WHERE h.wallpaper_id=w.id) AS last_used FROM wallpapers w");
        let sql = format!("{sql} WHERE
          (?1='' OR instr(lower(w.name), lower(?1))>0 OR instr(lower(w.description),lower(?1))>0
          OR EXISTS(SELECT 1 FROM wallpaper_tags wt JOIN tags t ON t.id=wt.tag_id
            WHERE wt.wallpaper_id=w.id AND instr(lower(t.name),lower(?1))>0))
          AND (?2='all' OR (?2='favorites' AND EXISTS(SELECT 1 FROM favorites WHERE wallpaper_id=w.id))
            OR (?2='recent' AND last_used IS NOT NULL) OR w.type=?2)
          AND (?3='' OR c.slug=?3) ORDER BY {order} LIMIT ?4 OFFSET ?5");
        let db = self.connection()?;
        let mut statement = db.prepare(&sql)?;
        let rows = statement.query_map(
            params![
                query,
                filter,
                category,
                PAGE_SIZE,
                u64::from(page) * u64::from(PAGE_SIZE)
            ],
            wallpaper,
        )?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn get(&self, id: i64) -> Result<Wallpaper> {
        self.connection()?
            .query_row(&format!("{PROJECTION} WHERE w.id=?1"), [id], wallpaper)
            .optional()?
            .ok_or(Error::NotFound)
    }

    pub fn favorite(&self, id: i64, enabled: bool) -> Result<()> {
        let db = self.connection()?;
        if enabled {
            db.execute(
                "INSERT INTO favorites(wallpaper_id) VALUES(?1) ON CONFLICT DO NOTHING",
                [id],
            )?;
        } else {
            db.execute("DELETE FROM favorites WHERE wallpaper_id=?1", [id])?;
        }
        Ok(())
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .connection()?
            .query_row("SELECT value FROM settings WHERE key=?1", [key], |row| {
                row.get(0)
            })
            .optional()?)
    }

    pub fn put_setting(&self, key: &str, value: &str) -> Result<()> {
        self.connection()?.execute(
            "INSERT INTO settings VALUES (?1,?2)
            ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn sample_needs_repair(&self, name: &str) -> Result<bool> {
        let sample: Option<(String, String, String)> = self
            .connection()?
            .query_row(
                "SELECT file_path,thumbnail_path,file_hash FROM wallpapers
                 WHERE name=?1 AND author='AuraWallpaper' AND license='CC0-1.0'",
                [name],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        Ok(sample.is_some_and(|(original, thumb, hash)| {
            let original = Path::new(&original);
            let thumb = Path::new(&thumb);
            !original.starts_with(self.root.join("media"))
                || !thumb.starts_with(self.root.join("thumbs"))
                || !original.is_file()
                || !thumb.is_file()
                || !self
                    .root
                    .join("variants")
                    .join(format!("{hash}.jpg"))
                    .is_file()
        }))
    }

    pub fn import(&self, path: &Path) -> Result<Wallpaper> {
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or(Error::InvalidMedia)?;
        self.import_named(path, name, None)
    }

    pub fn import_named(
        &self,
        path: &Path,
        name: &str,
        sample_category: Option<&str>,
    ) -> Result<Wallpaper> {
        let extension = path
            .extension()
            .and_then(|part| part.to_str())
            .ok_or(Error::InvalidMedia)?
            .to_ascii_lowercase();
        let kind = match extension.as_str() {
            "jpg" | "jpeg" | "png" | "webp" | "bmp" => "static",
            "mp4" | "webm" | "mkv" | "mov" | "gif" => "live",
            _ => return Err(Error::InvalidMedia),
        };
        use std::os::windows::fs::OpenOptionsExt;
        // Share reads only, keeping the bytes stable between hashing and copying.
        let mut source = fs::OpenOptions::new().read(true).share_mode(1).open(path)?;
        let metadata = source.metadata()?;
        let size = metadata.len();
        if size == 0 || size > MAX_BYTES || !metadata.is_file() {
            return Err(Error::InvalidMedia);
        }
        let mut hasher = Sha256::new();
        let mut buffer = vec![0; 128 * 1024];
        let mut remaining = size;
        while remaining > 0 {
            let limit = buffer.len().min(remaining as usize);
            let bytes = source.read(&mut buffer[..limit])?;
            if bytes == 0 {
                return Err(Error::InvalidMedia);
            }
            hasher.update(&buffer[..bytes]);
            remaining -= bytes as u64;
        }
        let hash = format!("{:x}", hasher.finalize());
        // Serialize media writes while allowing SQLite reads and lightweight updates.
        let _guard = self.media_work.lock().map_err(|_| Error::Internal)?;
        let db = self.connection()?;
        let existing: Option<i64> = db
            .query_row(
                "SELECT id FROM wallpapers WHERE file_hash=?1",
                [&hash],
                |row| row.get(0),
            )
            .optional()?;
        let existing = if existing.is_none() && sample_category.is_some() {
            db.query_row(
                "SELECT id FROM wallpapers WHERE name=?1 AND author='AuraWallpaper' AND license='CC0-1.0'",
                [name],
                |row| row.get(0),
            )
            .optional()?
        } else {
            existing
        };
        drop(db);
        if let Some(id) = existing {
            if sample_category.is_none() || !self.sample_needs_repair(name)? {
                return self.get(id);
            }
        }
        let original = self.root.join("media").join(format!("{hash}.{extension}"));
        let thumb = self.root.join("thumbs").join(format!("{hash}.jpg"));
        let target = self.root.join("variants").join(format!("{hash}.jpg"));
        let [write_original, write_thumb, write_target] =
            [&original, &thumb, &target].map(|path| existing.is_none() || !path.is_file());
        let result = (|| -> Result<i64> {
            if write_original {
                use std::io::{Seek, SeekFrom};
                source.seek(SeekFrom::Start(0))?;
                let mut out = fs::File::create(&original)?;
                let copied = std::io::copy(&mut source.take(size + 1), &mut out)?;
                out.flush()?;
                if copied != size {
                    return Err(Error::InvalidMedia);
                }
            }
            let info = if kind == "static" {
                let mut reader = ImageReader::open(&original)?.with_guessed_format()?;
                let mut limits = Limits::default();
                limits.max_image_width = Some(16384);
                limits.max_image_height = Some(16384);
                limits.max_alloc = Some(256 * 1024 * 1024);
                reader.limits(limits);
                if write_thumb || write_target {
                    let image = reader.decode()?;
                    if write_thumb {
                        image.thumbnail(640, 380).into_rgb8().save(&thumb)?;
                    }
                    if write_target {
                        image.into_rgb8().save(&target)?;
                    }
                }
                MediaInfo {
                    width: image_width(&target)?,
                    height: image_height(&target)?,
                    ..MediaInfo::default()
                }
            } else {
                let info = media::inspect(&self.tools, &original)?;
                media::frame(&self.tools, &original, &target, 1920)?;
                media::frame(&self.tools, &original, &thumb, 640)?;
                info
            };
            let (author, license) = if sample_category.is_some() {
                (Some("AuraWallpaper"), Some("CC0-1.0"))
            } else {
                (None, None)
            };
            let db = self.connection()?;
            if let Some(id) = existing {
                db.execute(
                    "UPDATE wallpapers SET file_path=?1,thumbnail_path=?2,width=?3,height=?4,
                     file_size=?5,file_hash=?6 WHERE id=?7",
                    params![
                        original.to_string_lossy(),
                        thumb.to_string_lossy(),
                        info.width,
                        info.height,
                        size,
                        hash,
                        id
                    ],
                )?;
                return Ok(id);
            }
            db.execute("INSERT INTO wallpapers(name,type,file_path,thumbnail_path,width,height,file_size,file_hash,
                 category_id,author,license,fps,duration,codec)
                VALUES(?1,?2,?3,?4,?5,?6,?7,?8,(SELECT id FROM categories WHERE slug=?9),?10,?11,?12,?13,?14)",
                params![name,kind,original.to_string_lossy(),thumb.to_string_lossy(), info.width,info.height,size,
                    hash,sample_category,author,license,info.fps,info.duration,info.codec])?;
            Ok(db.last_insert_rowid())
        })();
        if result.is_err() {
            for (path, written) in [
                (&original, write_original),
                (&thumb, write_thumb),
                (&target, write_target),
            ] {
                if written {
                    let _ = fs::remove_file(path);
                }
            }
        }
        self.get(result?)
    }

    pub fn fallback(&self, id: i64) -> Result<PathBuf> {
        let hash: String = self
            .connection()?
            .query_row("SELECT file_hash FROM wallpapers WHERE id=?1", [id], |r| {
                r.get(0)
            })
            .optional()?
            .ok_or(Error::NotFound)?;
        Ok(self.root.join("variants").join(format!("{hash}.jpg")))
    }

    pub fn record_apply(&self, id: i64, monitor: &str, position: &str) -> Result<()> {
        let mut db = self.connection()?;
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO wallpaper_history(wallpaper_id,monitor_id) VALUES(?1,?2)",
            params![id, monitor],
        )?;
        if monitor.is_empty() {
            tx.execute("DELETE FROM monitor_profiles", [])?;
        }
        tx.execute("INSERT INTO monitor_profiles(monitor_id,wallpaper_id,scaling_mode) VALUES(?1,?2,?3)
            ON CONFLICT(monitor_id) DO UPDATE SET wallpaper_id=excluded.wallpaper_id,scaling_mode=excluded.scaling_mode",
            params![monitor,id,position])?;
        tx.commit()?;
        Ok(())
    }

    pub fn previous(&self, monitor: &str) -> Result<(i64, String)> {
        let db = self.connection()?;
        db.query_row("SELECT h.wallpaper_id,p.scaling_mode FROM wallpaper_history h
          JOIN monitor_profiles p ON p.monitor_id=h.monitor_id WHERE h.monitor_id=?1 AND h.wallpaper_id<>p.wallpaper_id
          ORDER BY h.id DESC LIMIT 1", [monitor], |row| Ok((row.get(0)?,row.get(1)?)))
          .optional()?.ok_or(Error::NotFound)
    }

    pub fn profiles(&self) -> Result<Vec<(i64, String, String)>> {
        let db = self.connection()?;
        let mut query = db.prepare(
            "SELECT wallpaper_id,monitor_id,scaling_mode FROM monitor_profiles ORDER BY monitor_id",
        )?;
        let rows = query.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn tools(&self) -> &Path {
        &self.tools
    }

    pub fn preview(&self, id: i64) -> Result<PathBuf> {
        let wallpaper = self.get(id)?;
        if wallpaper.kind != "live" {
            return Err(Error::InvalidInput);
        }
        let output = self.root.join("previews").join(format!("{id}.mp4"));
        let _guard = self.preview_work.lock().map_err(|_| Error::Internal)?;
        if !output.is_file() {
            media::preview(&self.tools, &wallpaper.file_path, &output)?;
        }
        Ok(output)
    }

    pub fn optimize(&self, id: i64, width: u32, fps: u32) -> Result<()> {
        self.optimize_cancellable(id, width, fps, None)
    }

    pub fn optimize_cancellable(
        &self,
        id: i64,
        width: u32,
        fps: u32,
        cancel: Option<&std::sync::atomic::AtomicBool>,
    ) -> Result<()> {
        let wallpaper = self.get(id)?;
        if wallpaper.kind != "live" {
            return Err(Error::InvalidInput);
        }
        let output = self
            .root
            .join("variants")
            .join(format!("{id}-{width}-{fps}.mp4"));
        let _guard = loop {
            if crate::variants::cancelled(cancel) {
                return Err(Error::MediaTool);
            }
            match self.variant_work.try_lock() {
                Ok(guard) => break guard,
                Err(std::sync::TryLockError::WouldBlock) => {
                    std::thread::sleep(std::time::Duration::from_millis(40));
                }
                Err(std::sync::TryLockError::Poisoned(_)) => return Err(Error::Internal),
            }
        };
        if output.is_file() {
            return Ok(());
        }
        media::optimize(
            &self.tools,
            &wallpaper.file_path,
            &output,
            width,
            fps,
            cancel,
        )?;
        let size = output.metadata()?.len();
        let mut db = self.connection()?;
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO optimized_variants(wallpaper_id,file_path,resolution,fps,codec,file_size)
            VALUES(?1,?2,?3,?4,'h264',?5) ON CONFLICT(file_path) DO NOTHING",
            params![id, output.to_string_lossy(), width.to_string(), fps, size],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn best_variant(&self, id: i64, width: u32, fps: u32) -> Result<Option<PathBuf>> {
        let path = self
            .root
            .join("variants")
            .join(format!("{id}-{width}-{fps}.mp4"));
        Ok(path.is_file().then_some(path))
    }
}

fn image_width(path: &Path) -> Result<u32> {
    Ok(image::image_dimensions(path)?.0)
}
fn image_height(path: &Path) -> Result<u32> {
    Ok(image::image_dimensions(path)?.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_library_import_search_favorite_history() -> Result<()> {
        let root =
            std::env::temp_dir().join(format!("aurawallpaper-library-test-{}", std::process::id()));
        let library = Library::open(root.clone(), root.join("tools"))?;
        let result = (|| -> Result<()> {
            let first = root.join("Violet.png");
            let second = root.join("Emerald.png");
            image::RgbImage::from_pixel(48, 32, image::Rgb([31, 20, 99])).save(&first)?;
            image::RgbImage::from_pixel(32, 48, image::Rgb([17, 123, 80])).save(&second)?;
            let a = library.import(&first)?;
            let b = library.import(&second)?;
            assert_eq!(library.import(&first)?.id, a.id);
            assert_eq!(library.list("violet", "all", "", 0, "name")?[0].id, a.id);
            library.favorite(b.id, true)?;
            assert_eq!(library.list("", "favorites", "", 0, "newest")?[0].id, b.id);
            library.record_apply(a.id, "", "fill")?;
            library.record_apply(b.id, "", "fit")?;
            assert_eq!(library.previous("")?.0, a.id);
            assert!(library.fallback(a.id)?.is_file());
            Ok(())
        })();
        drop(library);
        let _ = fs::remove_dir_all(root);
        result
    }

    #[test]
    fn migration_is_idempotent_and_enables_foreign_keys() -> Result<()> {
        let mut conn = Connection::open_in_memory()?;
        migrate(&mut conn)?;
        migrate(&mut conn)?;
        let categories: u32 =
            conn.query_row("SELECT count(*) FROM categories", [], |row| row.get(0))?;
        assert_eq!(categories, 14);
        assert!(conn
            .execute("INSERT INTO favorites(wallpaper_id) VALUES(99999)", [])
            .is_err());
        Ok(())
    }
}
