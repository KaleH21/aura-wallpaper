use crate::{
    error::{Error, Result},
    library::Library,
    media::NO_WINDOW,
    player::Job,
};
use rusqlite::params;
use serde::Serialize;
use std::{
    collections::HashSet,
    fs,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
        Mutex,
    },
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, Url};

const MAX_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;
const EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "bmp", "mp4", "webm", "mkv", "mov", "gif",
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Transfer {
    id: i64,
    name: String,
    status: String,
    downloaded_bytes: u64,
    bytes_per_second: u64,
}

pub struct Queue {
    work: SyncSender<i64>,
    cancelled: Mutex<HashSet<i64>>,
    shutting_down: AtomicBool,
}

fn parse(value: &str) -> Result<(String, String)> {
    if value.len() > 2048 {
        return Err(Error::InvalidInput);
    }
    let mut url = Url::parse(value).map_err(|_| Error::InvalidInput)?;
    let domain = url.domain().ok_or(Error::InvalidInput)?;
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || !domain.contains('.')
        || domain.ends_with(".local")
        || domain.ends_with(".localhost")
    {
        return Err(Error::InvalidInput);
    }
    let basename = url
        .path_segments()
        .and_then(|mut segments| segments.next_back())
        .ok_or(Error::InvalidInput)?;
    let (name, ext) = basename.rsplit_once('.').ok_or(Error::InvalidInput)?;
    if name.is_empty()
        || name.len() > 100
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.'))
        || !EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())
    {
        return Err(Error::InvalidInput);
    }
    let label = format!("{name}.{}", ext.to_ascii_lowercase());
    url.set_fragment(None);
    Ok((url.to_string(), label))
}

impl Queue {
    pub fn start(app: &AppHandle) -> Result<Self> {
        let library = app.state::<Library>();
        library.connection()?.execute(
            "UPDATE downloads SET status='interrupted' WHERE status IN ('queued','downloading')",
            [],
        )?;
        let (work, pending) = mpsc::sync_channel(16);
        let handle = app.clone();
        std::thread::spawn(move || {
            while let Ok(id) = pending.recv() {
                let queue = handle.state::<Queue>();
                if queue.shutting_down.load(Ordering::Acquire) {
                    break;
                }
                let library = handle.state::<Library>();
                if let Err(error) = queue.transfer(&library, id) {
                    let status = if queue
                        .cancelled
                        .lock()
                        .is_ok_and(|mut items| items.remove(&id))
                    {
                        "cancelled"
                    } else {
                        "interrupted"
                    };
                    let _ = update(&library, id, status);
                    let _ = handle.emit("download-error", serde_json::json!(error));
                } else {
                    let _ = handle.emit("library-changed", ());
                }
            }
        });
        Ok(Self {
            work,
            cancelled: Mutex::new(HashSet::new()),
            shutting_down: AtomicBool::new(false),
        })
    }

    pub fn enqueue(&self, library: &Library, value: &str) -> Result<i64> {
        let (url, name) = parse(value)?;
        let db = library.connection()?;
        db.execute(
            "INSERT INTO downloads(source_url,destination_path,status) VALUES(?1,?2,'queued')",
            params![url, name],
        )?;
        let id = db.last_insert_rowid();
        if self.work.try_send(id).is_err() {
            db.execute(
                "UPDATE downloads SET status='interrupted' WHERE id=?1",
                [id],
            )?;
            return Err(Error::Internal);
        }
        Ok(id)
    }

    pub fn retry(&self, library: &Library, id: i64) -> Result<()> {
        let db = library.connection()?;
        if db.execute("UPDATE downloads SET status='queued' WHERE id=?1 AND status IN ('cancelled','interrupted')", [id])? != 1 {
            return Err(Error::InvalidInput);
        }
        if self.work.try_send(id).is_err() {
            db.execute(
                "UPDATE downloads SET status='interrupted' WHERE id=?1",
                [id],
            )?;
            return Err(Error::Internal);
        }
        Ok(())
    }

    pub fn cancel(&self, library: &Library, id: i64) -> Result<()> {
        let db = library.connection()?;
        let status: String =
            db.query_row("SELECT status FROM downloads WHERE id=?1", [id], |row| {
                row.get(0)
            })?;
        if !matches!(status.as_str(), "queued" | "downloading") {
            return Err(Error::InvalidInput);
        }
        self.cancelled
            .lock()
            .map_err(|_| Error::Internal)?
            .insert(id);
        Ok(())
    }

    pub fn stop(&self) {
        self.shutting_down.store(true, Ordering::Release);
    }

    fn is_cancelled(&self, id: i64) -> bool {
        self.shutting_down.load(Ordering::Acquire)
            || self.cancelled.lock().is_ok_and(|items| items.contains(&id))
    }

    fn transfer(&self, library: &Library, id: i64) -> Result<()> {
        if self.is_cancelled(id) {
            return Err(Error::Transfer);
        }
        let (url, filename): (String, String) = library.connection()?.query_row(
            "SELECT source_url,destination_path FROM downloads WHERE id=?1 AND status='queued'",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let (url, _) = parse(&url)?;
        let directory = library.root().join("downloads").join(id.to_string());
        fs::create_dir_all(&directory)?;
        let partial = directory.join("partial");
        let content = directory.join(filename);
        let curl = system_curl()?;
        let job = Job::new()?;
        update(library, id, "downloading")?;
        let previous = partial.metadata().map_or(0, |f| f.len());
        let mut child = Command::new(curl)
            .creation_flags(NO_WINDOW)
            .args([
                "-q",
                "--globoff",
                "--proto",
                "=https",
                "--noproxy",
                "*",
                "--max-redirs",
                "0",
                "--connect-timeout",
                "10",
                "--max-time",
                "600",
                "--speed-time",
                "20",
                "--speed-limit",
                "1024",
                "--max-filesize",
                &MAX_DOWNLOAD_BYTES.to_string(),
                "--silent",
                "--fail",
                "--continue-at",
                "-",
                "--write-out",
                "%{response_code} %{content_type}",
                "--output",
            ])
            .arg(&partial)
            .arg("--")
            .arg(url)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()?;
        if let Err(error) = job.attach(&child) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
        let start = std::time::Instant::now();
        loop {
            let bytes = partial.metadata().map_or(0, |f| f.len());
            if self.is_cancelled(id) || bytes > MAX_DOWNLOAD_BYTES {
                let _ = child.kill();
                let _ = child.wait();
                if bytes > MAX_DOWNLOAD_BYTES {
                    let _ = fs::remove_file(&partial);
                }
                return Err(Error::Transfer);
            }
            let speed = bytes.saturating_sub(previous) / start.elapsed().as_secs().max(1);
            library.connection()?.execute(
                "UPDATE downloads SET downloaded_bytes=?1,bytes_per_second=?2 WHERE id=?3",
                params![bytes, speed, id],
            )?;
            if child.try_wait()?.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
        let output = child.wait_with_output()?;
        let output_text = String::from_utf8_lossy(&output.stdout);
        let (code, mime) = output_text.split_once(' ').unwrap_or(("", ""));
        if code == "416" || (!output.status.success() && code == "200" && previous > 0) {
            let _ = fs::remove_file(&partial);
        }
        if !output.status.success() || !matches!(code, "200" | "206") {
            return Err(Error::Transfer);
        }
        let mime = mime.trim().to_ascii_lowercase();
        if !mime.starts_with("image/")
            && !mime.starts_with("video/")
            && mime != "application/octet-stream"
        {
            let _ = fs::remove_file(&partial);
            return Err(Error::InvalidMedia);
        }
        fs::rename(&partial, &content)?;
        let imported = library.import(&content);
        let _ = fs::remove_file(&content);
        let _ = fs::remove_dir(&directory);
        imported?;
        update(library, id, "complete")
    }
}

fn update(library: &Library, id: i64, status: &str) -> Result<()> {
    library.connection()?.execute(
        "UPDATE downloads SET status=?1,bytes_per_second=0 WHERE id=?2",
        params![status, id],
    )?;
    Ok(())
}

pub fn list(library: &Library) -> Result<Vec<Transfer>> {
    let db = library.connection()?;
    let mut query = db.prepare("SELECT id,destination_path,status,downloaded_bytes,bytes_per_second FROM downloads ORDER BY id DESC LIMIT 100")?;
    let rows = query.query_map([], |row| {
        Ok(Transfer {
            id: row.get(0)?,
            name: row.get(1)?,
            status: row.get(2)?,
            downloaded_bytes: row.get(3)?,
            bytes_per_second: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn system_curl() -> Result<PathBuf> {
    use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
    let mut buffer = [0u16; 260];
    // The system supplies a trusted directory independent of the process PATH.
    let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    if length == 0 || length >= buffer.len() {
        return Err(Error::MissingTool);
    }
    let path = PathBuf::from(String::from_utf16_lossy(&buffer[..length])).join("curl.exe");
    path.is_file().then_some(path).ok_or(Error::MissingTool)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_only_direct_https_media() {
        assert!(parse("https://example.com/wallpaper.png").is_ok());
        for unsafe_url in [
            "http://example.com/clip.mp4",
            "https://127.0.0.1/test.mp4",
            "https://example.com/image.exe",
            "https://user@example.com/a.jpg",
            "https://example.com/%2e%2e%2fa.mp4",
        ] {
            assert!(parse(unsafe_url).is_err(), "{unsafe_url}");
        }
    }
}
