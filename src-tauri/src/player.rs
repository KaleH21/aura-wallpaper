use crate::{
    desktop::{Host, Monitor},
    error::Result,
    media,
};
use serde::Serialize;
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver},
    },
    time::{Duration, Instant},
};
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{CloseHandle, HANDLE},
        System::{
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
                SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
                JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            },
            Pipes::PeekNamedPipe,
            Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
        },
    },
};

static PIPE_ID: AtomicU64 = AtomicU64::new(1);

pub(crate) struct Job(HANDLE);
impl Job {
    pub(crate) fn new() -> Result<Self> {
        // Closing the owned job terminates the player after an unexpected core exit.
        unsafe {
            let job = Self(CreateJobObjectW(None, PCWSTR::null())?);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                std::mem::size_of_val(&limits) as u32,
            )?;
            Ok(job)
        }
    }
    pub(crate) fn attach(&self, child: &Child) -> Result<()> {
        unsafe {
            AssignProcessToJobObject(self.0, HANDLE(child.as_raw_handle()))?;
        }
        Ok(())
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

struct Player {
    child: Child,
    _job: Job,
    host: Host,
    pipe: String,
    decoder_report: Option<Receiver<bool>>,
}

impl Player {
    fn start(
        tools: &Path,
        input: &Path,
        monitor: &Monitor,
        scaling: &str,
        audio: bool,
        limited: bool,
    ) -> Result<Self> {
        let host = Host::create(monitor)?;
        let job = Job::new()?;
        let pipe = format!(
            r"\\.\pipe\AuraWallpaper-{}-{}",
            std::process::id(),
            PIPE_ID.fetch_add(1, Ordering::Relaxed)
        );
        let (aspect, pan, unscaled) = match scaling {
            "stretch" => ("no", "0", "no"),
            "center" => ("yes", "0", "yes"),
            "fit" => ("yes", "0", "no"),
            _ => ("yes", "1", "no"),
        };
        let mut command = Command::new(media::tool(tools, "mpv")?);
        command
            .current_dir(tools)
            .creation_flags(media::NO_WINDOW)
            .args(["--no-config", "--no-terminal", "--no-input-default-bindings", "--no-input-cursor",
                "--input-cursor-passthrough=yes",
                "--no-osc", "--load-scripts=no", "--sid=no", "--no-ytdl", "--load-unsafe-playlists=no",
                "--demuxer=lavf", "--demuxer-lavf-o=protocol_whitelist=file,format_whitelist=%21%mov,matroska,webm,gif",
                "--loop-file=inf", "--mute=yes", "--vo=gpu", "--gpu-api=d3d11", "--hwdec=d3d11va",
                "--video-sync=audio", "--no-resume-playback"])
            .arg(if audio { "--aid=auto" } else { "--aid=no" })
            .arg(format!("--wid={}", host.id()))
            .arg(format!("--input-ipc-server={pipe}"))
            .arg(format!("--keepaspect={aspect}"))
            .arg(format!("--panscan={pan}"))
            .arg(format!("--video-unscaled={unscaled}"));
        if limited {
            command.args([
                "--demuxer-max-bytes=8MiB",
                "--demuxer-max-back-bytes=0",
                "--demuxer-readahead-secs=1",
                "--vd-lavc-threads=2",
            ]);
        }
        let mut child = command
            .arg("--")
            .arg(input)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        if let Err(error) = job.attach(&child) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
        let decoder_report = limited.then(|| {
            let (send, report) = mpsc::sync_channel(1);
            let pipe = pipe.clone();
            std::thread::spawn(move || {
                if let Some(hardware) = probe_decoder(&pipe) {
                    let _ = send.send(hardware);
                }
            });
            report
        });
        Ok(Self {
            child,
            _job: job,
            host,
            pipe,
            decoder_report,
        })
    }

    fn pause(&self, paused: bool) -> Result<()> {
        let mut pipe = connect_pipe(&self.pipe)?;
        writeln!(
            pipe,
            "{}",
            serde_json::json!({"command": ["set_property", "pause", paused]})
        )?;
        Ok(())
    }

    fn responsive(&mut self) -> bool {
        self.host.healthy() && matches!(self.child.try_wait(), Ok(None))
    }
}

fn connect_pipe(name: &str) -> std::io::Result<std::fs::File> {
    // MPV may still be closing the previous client when commands arrive close together.
    for _ in 0..8 {
        match OpenOptions::new().read(true).write(true).open(name) {
            Err(error) if error.raw_os_error() == Some(231) => {
                std::thread::sleep(Duration::from_millis(5))
            }
            connected => return connected,
        }
    }
    OpenOptions::new().read(true).write(true).open(name)
}

fn probe_decoder(name: &str) -> Option<bool> {
    let deadline = Instant::now() + Duration::from_secs(6);
    let mut pipe = loop {
        if Instant::now() >= deadline {
            return None;
        }
        if let Ok(pipe) = connect_pipe(name) {
            break pipe;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let mut buffer = Vec::with_capacity(512);
    while Instant::now() < deadline {
        let ready = read_property(&mut pipe, &mut buffer, "vo-configured", 1, deadline)?;
        if ready.as_bool() == Some(true) {
            let decoder = read_property(&mut pipe, &mut buffer, "hwdec-current", 2, deadline)?;
            match decoder.as_str() {
                Some("no") => return Some(false),
                Some(name) if !name.is_empty() => return Some(true),
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    None
}

fn read_property(
    pipe: &mut std::fs::File,
    buffer: &mut Vec<u8>,
    property: &str,
    id: u32,
    deadline: Instant,
) -> Option<serde_json::Value> {
    writeln!(
        pipe,
        "{}",
        serde_json::json!({"command": ["get_property", property], "request_id": id})
    )
    .ok()?;
    let mut chunk = [0; 1024];
    while Instant::now() < deadline {
        while let Some(end) = buffer.iter().position(|&byte| byte == b'\n') {
            let reply = serde_json::from_slice::<serde_json::Value>(&buffer[..end]).ok();
            buffer.drain(..=end);
            if let Some(mut reply) = reply.filter(|reply| reply["request_id"] == id) {
                return Some(reply["data"].take());
            }
        }
        let mut available = 0;
        // Only this worker reads its handle. Peek avoids waiting on an empty pipe.
        unsafe {
            PeekNamedPipe(
                HANDLE(pipe.as_raw_handle()),
                None,
                0,
                None,
                Some(&mut available),
                None,
            )
            .ok()?;
        }
        if available == 0 {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        let limit = (available as usize).min(chunk.len());
        let read = pipe.read(&mut chunk[..limit]).ok()?;
        if read == 0 || buffer.len() + read > 8192 {
            return None;
        }
        buffer.extend_from_slice(&chunk[..read]);
    }
    None
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Idle,
    Optimizing,
    Loading,
    Playing,
    Paused,
    Stopping,
    Stopped,
    StaticFallback,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    Play,
    Hold,
    Release,
}

pub fn policy(paused: bool, game: bool, fullscreen: bool, eco: bool, battery: bool) -> Policy {
    if game || (eco && (fullscreen || battery)) {
        Policy::Release
    } else if paused || fullscreen {
        Policy::Hold
    } else {
        Policy::Play
    }
}

pub fn on_battery() -> bool {
    let mut power = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut power).is_ok() && power.ACLineStatus == 0 }
}

pub struct Desired {
    pub id: i64,
    pub source: PathBuf,
    pub dimensions: (u32, u32),
    pub fps: Option<f64>,
    pub fallback: PathBuf,
    pub scaling: String,
    pub monitor: Monitor,
    pub target: String,
}

pub struct Session {
    pub desired: Desired,
    player: Option<Player>,
    status: Status,
    failures: u8,
    retry_at: Instant,
    started_at: Option<Instant>,
    selected_source: Option<PathBuf>,
    covered_since: Option<Instant>,
    pub software_decode: bool,
    pub failed_variant: Option<crate::variants::Target>,
}

impl Session {
    pub fn new(desired: Desired) -> Self {
        Self {
            desired,
            player: None,
            status: Status::Idle,
            failures: 0,
            retry_at: Instant::now(),
            started_at: None,
            selected_source: None,
            covered_since: None,
            software_decode: false,
            failed_variant: None,
        }
    }

    pub fn status(&self) -> Status {
        self.status
    }

    pub fn player_id(&self) -> Option<u32> {
        self.player.as_ref().map(|player| player.child.id())
    }

    pub fn collect_decoder(&mut self) {
        if let Some(player) = &mut self.player {
            if let Some(hardware) = player
                .decoder_report
                .as_ref()
                .and_then(|report| report.try_recv().ok())
            {
                player.decoder_report = None;
                self.software_decode |= !hardware;
            }
        }
    }

    pub fn covered_for(&mut self, covered: bool, now: Instant) -> Duration {
        if covered {
            now.saturating_duration_since(*self.covered_since.get_or_insert(now))
        } else {
            self.covered_since = None;
            Duration::ZERO
        }
    }

    pub fn change_profile(&mut self) {
        self.select_source(None);
        self.software_decode = false;
        self.failed_variant = None;
    }

    pub fn select_source(&mut self, source: Option<PathBuf>) {
        if self.selected_source != source {
            self.release();
            self.selected_source = source;
            self.failures = 0;
            self.retry_at = Instant::now();
        }
    }

    pub fn waiting_for_variant(&mut self, failed: bool) {
        self.select_source(None);
        self.status = if failed {
            Status::Error
        } else {
            Status::Optimizing
        };
    }

    pub fn tick(&mut self, tools: &Path, intent: Policy, eco: bool, limited: bool) -> Result<()> {
        if self
            .player
            .as_mut()
            .is_some_and(|player| !player.responsive())
        {
            self.release();
            self.failures += 1;
            self.retry_at = Instant::now() + Duration::from_secs(3);
        } else if self
            .started_at
            .is_some_and(|start| start.elapsed() > Duration::from_secs(60))
        {
            self.failures = 0;
        }
        match intent {
            Policy::Release => {
                self.release();
                Ok(())
            }
            Policy::Hold => {
                if self.player.is_none() && self.status == Status::Optimizing {
                    self.status = Status::Paused;
                }
                if matches!(self.status, Status::Playing | Status::Loading) {
                    if let Some(player) = &self.player {
                        player.pause(true)?;
                        self.status = Status::Paused;
                    }
                }
                Ok(())
            }
            Policy::Play => {
                if let Some(player) = &self.player {
                    if self.status == Status::Paused {
                        player.pause(false)?;
                        self.status = Status::Playing;
                    } else if self.status == Status::Loading {
                        self.status = Status::Playing;
                    }
                    return Ok(());
                }
                if self.failures >= 3 {
                    self.status = Status::Error;
                    return Ok(());
                }
                if Instant::now() < self.retry_at {
                    return Ok(());
                }
                let Some(source) = &self.selected_source else {
                    return Ok(());
                };
                self.status = Status::Loading;
                match Player::start(
                    tools,
                    source,
                    &self.desired.monitor,
                    &self.desired.scaling,
                    !eco,
                    limited,
                ) {
                    Ok(player) => {
                        self.player = Some(player);
                        self.started_at = Some(Instant::now());
                        Ok(())
                    }
                    Err(error) => {
                        self.failures += 1;
                        self.retry_at = Instant::now() + Duration::from_secs(3);
                        self.status = Status::StaticFallback;
                        Err(error)
                    }
                }
            }
        }
    }

    pub fn stop(&mut self) {
        self.release();
        self.status = Status::Stopped;
    }

    pub fn release(&mut self) {
        if self.player.is_some() {
            self.status = Status::Stopping;
            self.player.take();
        }
        self.started_at = None;
        self.status = Status::StaticFallback;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires an interactive Windows desktop and pinned media tools"]
    fn native_workerw_video() -> Result<()> {
        let tools = PathBuf::from(
            std::env::var_os("AURAWALLPAPER_TEST_TOOLS").ok_or(crate::error::Error::MissingTool)?,
        );
        let input =
            std::env::temp_dir().join(format!("aurawallpaper-test-{}.mp4", std::process::id()));
        let result = (|| {
            let output = Command::new(media::tool(&tools, "ffmpeg")?)
                .args([
                    "-nostdin",
                    "-v",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=size=640x360:rate=24",
                    "-t",
                    "1",
                    "-an",
                    "-c:v",
                    "libx264",
                ])
                .arg(&input)
                .status()?;
            assert!(output.success(), "Could not create the test clip");
            let inspected = media::inspect(&tools, &input)?;
            assert_eq!((inspected.width, inspected.height), (640, 360));
            let monitor = crate::desktop::monitors()
                .expect("IDesktopWallpaper monitor enumeration failed")
                .into_iter()
                .find(|monitor| monitor.primary)
                .ok_or(crate::error::Error::DesktopUnavailable)?;
            // Exercise Balanced's audio-track option. The player remains muted at startup.
            let mut player = Player::start(&tools, &input, &monitor, "fill", true, true)
                .expect("Native MPV host creation failed");
            let until = Instant::now() + Duration::from_secs(4);
            use windows::Win32::UI::WindowsAndMessaging::{
                DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
            };
            let mut message = MSG::default();
            while Instant::now() < until {
                unsafe {
                    while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&message);
                        DispatchMessageW(&message);
                    }
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            assert!(
                player.responsive(),
                "MPV must stay alive after embedded playback starts"
            );
            assert!(
                player
                    .decoder_report
                    .as_ref()
                    .is_some_and(|report| report.try_recv().is_ok()),
                "MPV must report which decoder was active"
            );
            player.pause(true)?;
            player.pause(false)?;
            use std::io::{BufRead, BufReader};
            let pipe = player.pipe.clone();
            let (send, receive) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let query = (|| -> std::io::Result<String> {
                    let mut client = connect_pipe(&pipe)?;
                    writeln!(
                        client,
                        "{{\"command\":[\"get_property\",\"video-out-params\"],\"request_id\":71}}"
                    )?;
                    let mut reader = BufReader::new(client);
                    let mut reply = String::new();
                    reader.read_line(&mut reply)?;
                    Ok(reply)
                })();
                let _ = send.send(query);
            });
            let reply = receive
                .recv_timeout(Duration::from_secs(3))
                .expect("MPV property query timed out")?;
            let reply: serde_json::Value =
                serde_json::from_str(&reply).expect("MPV returned a JSON response");
            assert_eq!(reply["request_id"], 71);
            assert_eq!(
                reply["data"]["w"], 640,
                "MPV must have decoded and configured a video output"
            );

            use windows::Win32::{
                Foundation::WAIT_OBJECT_0,
                System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
            };
            // Keep an independent waiter. Windows can retain a terminated process object while other handles exist.
            let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, player.child.id())? };
            drop(player);
            let stopped = unsafe { WaitForSingleObject(process, 1000) };
            let _ = unsafe { CloseHandle(process) };
            assert_eq!(
                stopped, WAIT_OBJECT_0,
                "MPV must exit when the session is dropped"
            );
            Ok(())
        })();
        let _ = std::fs::remove_file(input);
        result
    }

    #[test]
    fn policy_prioritizes_releasing_resources() {
        assert!(policy(true, true, false, false, false) == Policy::Release);
        assert!(policy(false, false, false, true, true) == Policy::Release);
        assert!(policy(false, false, true, false, false) == Policy::Hold);
        assert!(policy(false, false, false, false, false) == Policy::Play);
    }
}
