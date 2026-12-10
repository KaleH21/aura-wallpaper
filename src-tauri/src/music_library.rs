use crate::{
    error::{Error, Result},
    library::Library,
    media,
};
use rusqlite::{params, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    ffi::OsString,
    fs,
    path::{Component, Path, PathBuf, Prefix},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};
use tauri::{AppHandle, Manager};

pub const PAGE_SIZE: u32 = 48;
pub const QUEUE_LIMIT: usize = 4096;
const MAX_IMPORT: usize = 128;
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
static COVER_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: i64,
    pub title: String,
    pub artist: Option<String>,
    pub duration: Option<f64>,
    pub cover: Option<PathBuf>,
    #[serde(skip)]
    pub path: PathBuf,
}

fn track(row: &Row<'_>) -> rusqlite::Result<Track> {
    Ok(Track {
        id: row.get(0)?,
        title: row.get(1)?,
        artist: row.get(2)?,
        duration: row.get(3)?,
        cover: row.get::<_, Option<String>>(4)?.map(PathBuf::from),
        path: PathBuf::from(row.get::<_, String>(5)?),
    })
}

pub fn get(library: &Library, id: i64) -> Result<Track> {
    library
        .connection()?
        .query_row(
            "SELECT id,title,artist,duration,cover,path FROM music_tracks WHERE id=?1",
            [id],
            track,
        )
        .optional()?
        .ok_or(Error::NotFound)
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    pub query: String,
    pub playlist_id: Option<i64>,
}

const FILTER: &str = "FROM music_tracks t LEFT JOIN music_playlist_items p
 ON p.track_id=t.id AND p.playlist_id=?2
 WHERE (?2 IS NULL OR p.track_id IS NOT NULL)
 AND (?1='' OR instr(lower(t.title), lower(?1))>0 OR instr(lower(t.artist), lower(?1))>0)";

fn validate_filter(filter: &Filter) -> Result<()> {
    if filter.query.len() > 512 {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

#[tauri::command]
pub async fn music_tracks(app: AppHandle, filter: Filter, page: u32) -> Result<Vec<Track>> {
    blocking(move || {
        validate_filter(&filter)?;
        let library = app.state::<Library>();
        let db = library.connection()?;
        let mut statement = db.prepare(&format!(
            "SELECT t.id,t.title,t.artist,t.duration,t.cover,t.path {FILTER}
            ORDER BY p.position,t.id DESC LIMIT ?3 OFFSET ?4"
        ))?;
        let rows = statement.query_map(
            params![
                filter.query,
                filter.playlist_id,
                PAGE_SIZE,
                u64::from(page) * u64::from(PAGE_SIZE)
            ],
            track,
        )?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    })
    .await
}

pub fn queue(library: &Library, filter: &Filter, id: i64) -> Result<Vec<i64>> {
    validate_filter(filter)?;
    let db = library.connection()?;
    // Keep a bounded window around the selected row, including selections on deep pages.
    let sql = format!("WITH playable AS (SELECT t.id, row_number() OVER (ORDER BY p.position,t.id DESC) AS slot {FILTER})
        SELECT id FROM playable WHERE slot >= MAX(1, (SELECT slot FROM playable WHERE id=?3)-?4)
        AND EXISTS(SELECT 1 FROM playable WHERE id=?3) ORDER BY slot LIMIT ?5");
    let mut statement = db.prepare(&sql)?;
    let rows = statement.query_map(
        params![
            filter.query,
            filter.playlist_id,
            id,
            QUEUE_LIMIT / 2,
            QUEUE_LIMIT
        ],
        |row| row.get(0),
    )?;
    let queue: Vec<_> = rows.collect::<rusqlite::Result<_>>()?;
    if queue.is_empty() {
        return Err(Error::NotFound);
    }
    Ok(queue)
}

pub async fn blocking<T: Send + 'static>(
    task: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|_| Error::Internal)?
}

pub fn demuxer(path: &Path) -> Result<&'static str> {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("mp3") => Ok("mp3"),
        Some("flac") => Ok("flac"),
        Some("wav") => Ok("wav"),
        _ => Err(Error::InvalidMedia),
    }
}

fn local_file(path: &Path) -> Result<PathBuf> {
    fn disk(path: &Path) -> bool {
        matches!(path.components().next(), Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
            && path.is_absolute()
    }
    if !disk(path) {
        return Err(Error::InvalidMedia);
    }
    let path = fs::canonicalize(path)?;
    if !disk(&path) {
        return Err(Error::InvalidMedia);
    }
    let file = path.metadata()?;
    if !file.is_file() || !(1..=MAX_FILE_BYTES).contains(&file.len()) {
        return Err(Error::InvalidMedia);
    }
    demuxer(&path)?;
    Ok(path)
}

pub fn playable(path: &Path) -> Result<PathBuf> {
    local_file(path)
}

fn inspect(library: &Library, path: &Path) -> Result<Track> {
    let format = demuxer(path)?;
    let input = [
        OsString::from("-protocol_whitelist"),
        OsString::from("file"),
        "-f".into(),
        format.into(),
        "-i".into(),
        path.as_os_str().to_owned(),
    ];
    let mut args: Vec<OsString> = [
        "-v",
        "error",
        "-of",
        "json",
        "-show_entries",
        "stream=codec_type:stream_disposition=attached_pic:format=duration:format_tags=title,artist",
    ]
    .into_iter()
    .map(Into::into)
    .collect();
    args.extend(input.clone());
    let data: Value = serde_json::from_slice(&media::run(
        library.tools(),
        "ffprobe",
        &args,
        Duration::from_secs(8),
    )?)
    .map_err(|_| Error::InvalidMedia)?;
    let streams = data["streams"].as_array().ok_or(Error::InvalidMedia)?;
    if !streams.iter().any(|stream| stream["codec_type"] == "audio") {
        return Err(Error::InvalidMedia);
    }
    let tag = |name: &str| {
        data["format"]["tags"]
            .as_object()?
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .and_then(|(_, value)| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.chars().take(256).collect::<String>())
    };
    let duration = data["format"]["duration"]
        .as_str()
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value > 0.0);
    let title = tag("title")
        .or_else(|| {
            path.file_stem()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .ok_or(Error::InvalidMedia)?;
    let mut cover = None;
    if streams
        .iter()
        .any(|stream| stream["disposition"]["attached_pic"] == 1)
    {
        let filename = format!(
            "cover-{}-{}-{}.jpg",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            COVER_ID.fetch_add(1, Ordering::Relaxed)
        );
        let output = library.root().join("music-covers").join(filename);
        let mut args: Vec<OsString> = ["-v", "error", "-nostdin", "-n", "-max_alloc", "67108864"]
            .into_iter()
            .map(Into::into)
            .collect();
        args.extend(input);
        args.extend(
            [
                "-map",
                "0:v:0",
                "-frames:v",
                "1",
                "-filter_threads",
                "1",
                "-vf",
                "scale=160:160:force_original_aspect_ratio=decrease",
                "-threads",
                "1",
                "-update",
                "1",
            ]
            .into_iter()
            .map(OsString::from),
        );
        args.push(output.as_os_str().to_owned());
        if media::run(library.tools(), "ffmpeg", &args, Duration::from_secs(5)).is_ok()
            && output.is_file()
        {
            cover = Some(output);
        } else {
            let _ = fs::remove_file(output);
        }
    }
    Ok(Track {
        id: 0,
        title,
        artist: tag("artist"),
        duration,
        cover,
        path: path.to_owned(),
    })
}

fn import(library: &Library, path: &Path, replace: Option<i64>) -> Result<bool> {
    let path = local_file(path)?;
    let path_text = path.to_str().ok_or(Error::InvalidMedia)?;
    let duplicate: Option<i64> = library
        .connection()?
        .query_row(
            "SELECT id FROM music_tracks WHERE path=?1",
            [path_text],
            |row| row.get(0),
        )
        .optional()?;
    if duplicate.is_some() && duplicate != replace {
        return if replace.is_some() {
            Err(Error::InvalidInput)
        } else {
            Ok(false)
        };
    }
    let metadata = inspect(library, &path)?;
    let cover = metadata.cover.as_deref().and_then(Path::to_str);
    let result = (|| -> Result<(bool, Option<PathBuf>)> {
        let db = library.connection()?;
        if let Some(id) = replace {
            let previous = cover_for(&db, id)?;
            db.execute("UPDATE music_tracks SET path=?1,title=?2,artist=?3,duration=?4,cover=?5 WHERE id=?6",
                params![path_text, metadata.title, metadata.artist, metadata.duration, cover, id])?;
            Ok((true, previous))
        } else {
            let added = db.execute("INSERT INTO music_tracks(path,title,artist,duration,cover) VALUES (?1,?2,?3,?4,?5) ON CONFLICT(path) DO NOTHING",
                params![path_text, metadata.title, metadata.artist, metadata.duration, cover])? == 1;
            Ok((added, None))
        }
    })();
    match result {
        Ok((true, previous)) => {
            remove_cover(library, previous);
            Ok(true)
        }
        other => {
            remove_cover(library, metadata.cover);
            other.map(|(added, _)| added)
        }
    }
}

fn cover_for(db: &rusqlite::Connection, id: i64) -> Result<Option<PathBuf>> {
    let cover = db
        .query_row("SELECT cover FROM music_tracks WHERE id=?1", [id], |row| {
            row.get::<_, Option<String>>(0)
        })
        .optional()?
        .ok_or(Error::NotFound)?;
    Ok(cover.map(PathBuf::from))
}

fn remove_cover(library: &Library, cover: Option<PathBuf>) {
    if let Some(path) =
        cover.filter(|path| path.parent() == Some(library.root().join("music-covers").as_path()))
    {
        let _ = fs::remove_file(path);
    }
}

pub fn remove_track(library: &Library, id: i64) -> Result<()> {
    let db = library.connection()?;
    let cover = cover_for(&db, id)?;
    db.execute("DELETE FROM music_tracks WHERE id=?1", [id])?;
    drop(db);
    remove_cover(library, cover);
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    added: usize,
    duplicates: usize,
    failures: Vec<ImportFailure>,
}

#[derive(Serialize)]
struct ImportFailure {
    file: String,
    error: Error,
}

#[tauri::command]
pub async fn music_import(app: AppHandle) -> Result<ImportReport> {
    blocking(move || {
        let files = picker().pick_files().unwrap_or_default();
        if files.len() > MAX_IMPORT {
            return Err(Error::InvalidInput);
        }
        let library = app.state::<Library>();
        let mut report = ImportReport {
            added: 0,
            duplicates: 0,
            failures: Vec::new(),
        };
        for path in files {
            match import(&library, &path, None) {
                Ok(true) => report.added += 1,
                Ok(false) => report.duplicates += 1,
                Err(error) => report.failures.push(ImportFailure {
                    file: path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    error,
                }),
            }
        }
        Ok(report)
    })
    .await
}

fn picker() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Audio", &["mp3", "flac", "wav"])
}

#[tauri::command]
pub async fn music_relink(app: AppHandle, id: i64) -> Result<bool> {
    blocking(move || {
        let Some(path) = picker().pick_file() else {
            return Ok(false);
        };
        import(&app.state::<Library>(), &path, Some(id))
    })
    .await
}

#[derive(Serialize)]
pub struct Playlist {
    id: i64,
    name: String,
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PlaylistEdit {
    Create { name: String },
    Rename { id: i64, name: String },
    Delete { id: i64 },
    Add { id: i64, track_id: i64 },
    Remove { id: i64, track_id: i64 },
}

#[tauri::command]
pub async fn music_playlists(app: AppHandle) -> Result<Vec<Playlist>> {
    blocking(move || {
        let library = app.state::<Library>();
        let db = library.connection()?;
        let mut statement =
            db.prepare("SELECT id,name FROM music_playlists ORDER BY name COLLATE NOCASE,id")?;
        let rows = statement.query_map([], |row| {
            Ok(Playlist {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    })
    .await
}

fn playlist_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(Error::InvalidInput);
    }
    Ok(name)
}

#[tauri::command]
pub async fn music_playlist_edit(app: AppHandle, edit: PlaylistEdit) -> Result<Option<i64>> {
    blocking(move || {
        let library = app.state::<Library>();
        let db = library.connection()?;
        match edit {
            PlaylistEdit::Create { name } => {
                db.execute("INSERT INTO music_playlists(name) VALUES(?1)", [playlist_name(&name)?])?;
                Ok(Some(db.last_insert_rowid()))
            }
            PlaylistEdit::Rename { id, name } => {
                db.execute("UPDATE music_playlists SET name=?1 WHERE id=?2", params![playlist_name(&name)?,id])?;
                Ok(None)
            }
            PlaylistEdit::Delete { id } => {
                db.execute("DELETE FROM music_playlists WHERE id=?1", [id])?;
                Ok(None)
            }
            PlaylistEdit::Add { id, track_id } => {
                db.execute("INSERT INTO music_playlist_items(playlist_id,track_id,position)
                  SELECT ?1,?2,COALESCE(MAX(position)+1,0) FROM music_playlist_items WHERE playlist_id=?1
                  ON CONFLICT(playlist_id,track_id) DO NOTHING", params![id,track_id])?;
                Ok(None)
            }
            PlaylistEdit::Remove { id, track_id } => {
                db.execute("DELETE FROM music_playlist_items WHERE playlist_id=?1 AND track_id=?2", params![id,track_id])?;
                Ok(None)
            }
        }
    }).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music_process::Audio;
    use std::time::Instant;

    #[test]
    #[ignore = "Requires the pinned FFmpeg, FFprobe and MPV tools and a Windows audio endpoint"]
    fn import_and_play_local_audio() -> Result<()> {
        let tools =
            PathBuf::from(std::env::var_os("AURAWALLPAPER_TEST_TOOLS").ok_or(Error::MissingTool)?);
        let temp = std::env::temp_dir();
        let root = temp.join(format!("aurawallpaper-music-test-{}", std::process::id()));
        fs::create_dir(&root)?;
        let result = (|| -> Result<()> {
            let db = rusqlite::Connection::open(root.join("library.sqlite3"))?;
            db.execute_batch(include_str!("../migrations/001_initial.sql"))?;
            db.execute_batch(include_str!("../migrations/002_download_speed.sql"))?;
            db.pragma_update(None, "user_version", 2)?;
            db.execute(
                "INSERT INTO settings(key,value) VALUES('theme','light')",
                [],
            )?;
            drop(db);
            let library = Library::open(root.clone(), tools.clone())?;
            assert_eq!(library.setting("theme")?.as_deref(), Some("light"));

            for format in ["mp3", "flac", "wav"] {
                let file = root.join(format!("Bản thử.{format}"));
                let mut args: Vec<OsString> = [
                    "-nostdin",
                    "-v",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=440:duration=3",
                    "-metadata",
                    "title=Bản thử",
                    "-metadata",
                    "artist=Aura",
                ]
                .into_iter()
                .map(Into::into)
                .collect();
                args.push(file.as_os_str().to_owned());
                media::run(&tools, "ffmpeg", &args, Duration::from_secs(8))?;
                assert!(import(&library, &file, None)?);
                assert!(!import(&library, &file, None)?);
            }
            let queue = queue(&library, &Filter::default(), 2)?;
            assert_eq!(queue, [3, 2, 1]);
            for id in queue {
                let track = get(&library, id)?;
                assert_eq!(track.title, "Bản thử");
                assert_eq!(track.artist.as_deref(), Some("Aura"));
                assert!(track.duration.is_some_and(|duration| duration >= 3.0));

                let mut player = Audio::start(&tools, &track, 0)?;
                let deadline = Instant::now() + Duration::from_secs(4);
                let mut loaded = false;
                let mut advanced = false;
                while Instant::now() < deadline && !(loaded && advanced) {
                    for event in player.events()? {
                        loaded |= event["event"] == "file-loaded";
                        advanced |= event["id"] == 1
                            && event["data"]
                                .as_f64()
                                .is_some_and(|position| position > 0.2);
                    }
                    std::thread::sleep(Duration::from_millis(25));
                }
                assert!(loaded && advanced, "{id} should load and advance");
                player.command(serde_json::json!(["set_property", "pause", true]))?;
                player.command(serde_json::json!(["seek", 1.0, "absolute+exact"]))?;
                let pid = player.pid();
                use windows::Win32::{
                    Foundation::{CloseHandle, WAIT_OBJECT_0},
                    System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
                };
                // Keep a waitable handle independent of the player so termination can be observed.
                let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid)? };
                drop(player);
                let stopped = unsafe { WaitForSingleObject(process, 1000) };
                let _ = unsafe { CloseHandle(process) };
                assert_eq!(stopped, WAIT_OBJECT_0);
            }
            let file = get(&library, 1)?.path;
            remove_track(&library, 1)?;
            assert!(file.is_file());
            Ok(())
        })();
        if let (Ok(path), Ok(temp)) = (fs::canonicalize(&root), fs::canonicalize(&temp)) {
            if path.parent() == Some(temp.as_path()) {
                let _ = fs::remove_dir_all(path);
            }
        }
        result
    }
}
