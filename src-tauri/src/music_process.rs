use crate::{
    error::{Error, Result},
    media,
    music_library::{self, Track},
    player::{connect_pipe, Job},
};
use serde_json::{json, Value};
use std::{
    fs::File,
    io::{Read, Write},
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::Path,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
use windows::Win32::{Foundation::HANDLE, System::Pipes::PeekNamedPipe};

static PIPE_ID: AtomicU64 = AtomicU64::new(0);
const MAX_BUFFER: usize = 32 * 1024;

pub struct Audio {
    child: Child,
    _job: Job,
    pipe: Option<File>,
    buffer: Vec<u8>,
}

impl Audio {
    #[cfg(test)]
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn start(tools: &Path, track: &Track, volume: u8) -> Result<Self> {
        let file = music_library::playable(&track.path)?;
        let format = music_library::demuxer(&file)?;
        let name = format!(
            r"\\.\pipe\AuraWallpaper-audio-{}-{}",
            std::process::id(),
            PIPE_ID.fetch_add(1, Ordering::Relaxed)
        );
        let job = Job::new()?;
        let mut child = Command::new(media::tool(tools, "mpv")?)
            .current_dir(tools)
            .creation_flags(media::NO_WINDOW)
            .args([
                "--no-config",
                "--no-terminal",
                "--no-input-default-bindings",
                "--load-scripts=no",
                "--no-osc",
                "--no-ytdl",
                "--vid=no",
                "--sid=no",
                "--force-window=no",
                "--no-resume-playback",
                "--input-media-keys=no",
                "--idle=yes",
                "--pause=yes",
                "--demuxer=lavf",
                "--demuxer-lavf-o=protocol_whitelist=file",
                "--demuxer-max-bytes=4MiB",
                "--demuxer-max-back-bytes=0",
                "--demuxer-readahead-secs=1",
            ])
            .arg(format!("--demuxer-lavf-format={format}"))
            .arg(format!("--volume={volume}"))
            .arg(format!("--input-ipc-server={name}"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        if let Err(error) = job.attach(&child) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
        let mut audio = Self {
            child,
            _job: job,
            pipe: None,
            buffer: Vec::with_capacity(2048),
        };
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if let Ok(pipe) = connect_pipe(&name) {
                audio.pipe = Some(pipe);
                break;
            }
            if audio.child.try_wait()?.is_some() || Instant::now() >= deadline {
                return Err(Error::MediaTool);
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        audio.command(json!(["observe_property", 1, "time-pos"]))?;
        audio.command(json!([
            "loadfile",
            file.to_str().ok_or(Error::InvalidMedia)?,
            "replace"
        ]))?;
        audio.command(json!(["set_property", "pause", false]))?;
        Ok(audio)
    }

    pub fn command(&mut self, command: Value) -> Result<()> {
        let pipe = self.pipe.as_mut().ok_or(Error::MediaTool)?;
        writeln!(pipe, "{}", json!({"command": command}))?;
        Ok(())
    }

    pub fn events(&mut self) -> Result<Vec<Value>> {
        if self.child.try_wait()?.is_some() {
            return Err(Error::MediaTool);
        }
        let pipe = self.pipe.as_mut().ok_or(Error::MediaTool)?;
        let mut available = 0;
        // This worker exclusively owns the pipe. Peek bounds each read to bytes already available.
        unsafe {
            PeekNamedPipe(
                HANDLE(pipe.as_raw_handle()),
                None,
                0,
                None,
                Some(&mut available),
                None,
            )?;
        }
        let mut bytes = [0; 4096];
        let count = (available as usize).min(bytes.len());
        if count != 0 {
            let read = pipe.read(&mut bytes[..count])?;
            if read == 0 || self.buffer.len() + read > MAX_BUFFER {
                return Err(Error::MediaTool);
            }
            self.buffer.extend_from_slice(&bytes[..read]);
        }
        let Some(end) = self.buffer.iter().rposition(|byte| *byte == b'\n') else {
            return Ok(Vec::new());
        };
        Ok(self
            .buffer
            .drain(..=end)
            .collect::<Vec<_>>()
            .split(|byte| *byte == b'\n')
            .filter_map(|line| serde_json::from_slice(line).ok())
            .collect())
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
