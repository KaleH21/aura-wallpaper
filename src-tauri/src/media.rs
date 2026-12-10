use crate::error::{Error, Result};
use crate::{
    player::Job,
    variants::{self, Target},
};
use serde_json::Value;
use std::{
    ffi::{OsStr, OsString},
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

pub const NO_WINDOW: u32 = 0x0800_0000;
const DEMUXERS: &str = "mov,matroska,webm,gif";

#[derive(Default)]
pub struct MediaInfo {
    pub width: u32,
    pub height: u32,
    pub fps: Option<f64>,
    pub duration: Option<f64>,
    pub codec: Option<String>,
}

pub fn tool(directory: &Path, name: &'static str) -> Result<PathBuf> {
    let path = directory.join(format!("{name}.exe"));
    path.is_file()
        .then_some(path)
        .ok_or(Error::MissingMediaTool(name))
}

pub(crate) fn run(
    directory: &Path,
    name: &'static str,
    args: &[OsString],
    timeout: Duration,
) -> Result<Vec<u8>> {
    run_media(directory, name, args, timeout, false, None)
}

fn run_media(
    directory: &Path,
    name: &'static str,
    args: &[OsString],
    timeout: Duration,
    background: bool,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<u8>> {
    if variants::cancelled(cancel) {
        return Err(Error::MediaTool);
    }
    let job = background.then(Job::new).transpose()?;
    let priority = if background {
        windows::Win32::System::Threading::BELOW_NORMAL_PRIORITY_CLASS.0
    } else {
        0
    };
    let mut child = Command::new(tool(directory, name)?)
        .args(args)
        .creation_flags(NO_WINDOW | priority)
        .current_dir(directory)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(if name == "ffprobe" {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .spawn()?;
    if let Some(job) = &job {
        if let Err(error) = job.attach(&child) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
    }
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(child.wait_with_output()?.stdout),
            Ok(Some(_)) => return Err(Error::MediaTool),
            Ok(None) if Instant::now() < deadline && !variants::cancelled(cancel) => {
                std::thread::sleep(Duration::from_millis(40))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::MediaTool);
            }
        }
    }
}

fn args(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}

fn safe_input(values: &mut Vec<OsString>, input: &Path) {
    values.extend(args(&[
        "-protocol_whitelist",
        "file",
        "-format_whitelist",
        DEMUXERS,
        "-i",
    ]));
    values.push(input.as_os_str().to_owned());
}

pub fn inspect(tools: &Path, input: &Path) -> Result<MediaInfo> {
    let mut argv = args(&[
        "-v",
        "error",
        "-of",
        "json",
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=codec_name,width,height,avg_frame_rate:format=duration",
    ]);
    safe_input(&mut argv, input);
    let output = run(tools, "ffprobe", &argv, Duration::from_secs(15))?;
    let data: Value = serde_json::from_slice(&output).map_err(|_| Error::MediaTool)?;
    let stream = &data["streams"][0];
    let width = stream["width"]
        .as_u64()
        .filter(|x| (1..=8192).contains(x))
        .ok_or(Error::InvalidMedia)? as u32;
    let height = stream["height"]
        .as_u64()
        .filter(|x| (1..=8192).contains(x))
        .ok_or(Error::InvalidMedia)? as u32;
    let fps = stream["avg_frame_rate"].as_str().and_then(|value| {
        let (n, d) = value.split_once('/')?;
        let ratio = n.parse::<f64>().ok()? / d.parse::<f64>().ok()?;
        (ratio.is_finite() && ratio > 0.0).then_some(ratio)
    });
    let duration = data["format"]["duration"]
        .as_str()
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value >= 0.0);
    Ok(MediaInfo {
        width,
        height,
        fps,
        duration,
        codec: stream["codec_name"].as_str().map(str::to_owned),
    })
}

pub fn frame(tools: &Path, input: &Path, output: &Path, width: u32) -> Result<()> {
    let mut argv = args(&["-nostdin", "-v", "error", "-y", "-threads", "2"]);
    safe_input(&mut argv, input);
    let scale = format!("scale='min({width},iw)':-2");
    argv.extend(args(&[
        "-map",
        "0:v:0",
        "-frames:v",
        "1",
        "-vf",
        &scale,
        "-q:v",
        "3",
        "-update",
        "1",
    ]));
    argv.push(output.as_os_str().to_owned());
    run(tools, "ffmpeg", &argv, Duration::from_secs(20))?;
    Ok(())
}

pub fn optimize(
    tools: &Path,
    input: &Path,
    output: &Path,
    width: u32,
    fps: u32,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    encode_variant(tools, input, output, Target { width, fps }, false, cancel)
}

pub fn preview(tools: &Path, input: &Path, output: &Path) -> Result<()> {
    encode_variant(
        tools,
        input,
        output,
        Target {
            width: 640,
            fps: 15,
        },
        true,
        None,
    )
}

fn encode_variant(
    tools: &Path,
    input: &Path,
    output: &Path,
    target: Target,
    preview: bool,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    let Target { width, fps } = target;
    if !(640..=3840).contains(&width) || !(15..=60).contains(&fps) {
        return Err(Error::InvalidInput);
    }
    let partial = output.with_extension("part.mp4");
    let mut argv = args(&[
        "-nostdin",
        "-v",
        "error",
        "-y",
        "-threads",
        "2",
        "-filter_threads",
        "2",
    ]);
    safe_input(&mut argv, input);
    if preview {
        argv.extend(args(&["-t", "10", "-maxrate", "600k", "-bufsize", "600k"]));
    }
    let height = width * 9 / 16;
    // Drop excess frames before scaling. Unknown source FPS uses the profile limit.
    let filter = format!("fps='if(gt(source_fps,0),min({fps},source_fps),{fps})',scale='min({width},iw)':'min({height},ih)':force_original_aspect_ratio=decrease:force_divisible_by=2");
    argv.extend(args(&[
        "-map",
        "0:v:0",
        "-vf",
        &filter,
        "-an",
        "-c:v",
        "libx264",
        "-threads",
        "2",
        "-pix_fmt",
        "yuv420p",
        "-preset",
        "veryfast",
        "-crf",
        "21",
        "-movflags",
        "+faststart",
    ]));
    argv.push(OsStr::new(&partial).to_owned());
    let result = run_media(
        tools,
        "ffmpeg",
        &argv,
        Duration::from_secs(if preview { 30 } else { 900 }),
        true,
        cancel,
    )
    .and_then(|_| {
        if variants::cancelled(cancel) {
            return Err(Error::MediaTool);
        }
        fs::rename(&partial, output).map_err(Error::from)
    });
    if result.is_err() {
        let _ = fs::remove_file(partial);
    }
    result.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires the pinned FFmpeg and FFprobe executables"]
    fn creates_bounded_profile_variants() -> Result<()> {
        let tools =
            PathBuf::from(std::env::var_os("AURAWALLPAPER_TEST_TOOLS").ok_or(Error::MissingTool)?);
        let folder = std::env::temp_dir().join(format!("aura-profile-test-{}", std::process::id()));
        fs::create_dir(&folder)?;
        let source = folder.join("fixture.mp4");
        let output = folder.join("variant.mp4");
        let result = (|| {
            let mut input = args(&[
                "-nostdin",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=1920x1080:rate=60",
                "-t",
                "0.5",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-threads",
                "2",
            ]);
            input.push(source.as_os_str().to_owned());
            run(&tools, "ffmpeg", &input, Duration::from_secs(20))?;
            for target in [variants::BALANCED, variants::ECO, variants::ECO_SOFTWARE] {
                optimize(&tools, &source, &output, target.width, target.fps, None)?;
                let info = inspect(&tools, &output)?;
                assert!(target.fits(info.width, info.height, info.fps), "{target:?}");
                assert_eq!(info.width, target.width);
                fs::remove_file(&output)?;
            }
            let cancel = AtomicBool::new(true);
            assert!(optimize(&tools, &source, &output, 1280, 15, Some(&cancel)).is_err());
            assert!(!output.exists());
            preview(&tools, &source, &output)?;
            let clip = inspect(&tools, &output)?;
            assert_eq!(clip.codec.as_deref(), Some("h264"));
            assert!(Target {
                width: 640,
                fps: 15
            }
            .fits(clip.width, clip.height, clip.fps));
            assert!(clip
                .duration
                .is_some_and(|seconds| seconds > 0.0 && seconds <= 10.0));
            Ok(())
        })();
        for path in [&source, &output, &output.with_extension("part.mp4")] {
            let _ = fs::remove_file(path);
        }
        let _ = fs::remove_dir(&folder);
        result
    }
}
