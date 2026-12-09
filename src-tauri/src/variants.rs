use crate::{
    error::{Error, Result},
    library::Library,
};
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, TryRecvError},
    Arc,
};
use tauri::{AppHandle, Manager};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Target {
    pub width: u32,
    pub fps: u32,
}

impl Target {
    pub fn fits(self, width: u32, height: u32, fps: Option<f64>) -> bool {
        width <= self.width
            && height <= self.width * 9 / 16
            && fps.is_some_and(|rate| rate.is_finite() && rate > 0.0 && rate <= f64::from(self.fps))
    }
}

pub const BALANCED: Target = Target {
    width: 1920,
    fps: 24,
};
pub const ECO: Target = Target {
    width: 1280,
    fps: 15,
};
pub const BALANCED_SOFTWARE: Target = Target {
    width: 1280,
    fps: 24,
};
pub const ECO_SOFTWARE: Target = Target {
    width: 960,
    fps: 15,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Request {
    pub id: i64,
    pub target: Target,
}

pub struct Encode {
    pub request: Request,
    cancel: Arc<AtomicBool>,
    result: Receiver<Result<()>>,
}

impl Encode {
    pub fn start(app: AppHandle, request: Request) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel);
        let (sender, result) = mpsc::sync_channel(1);
        tauri::async_runtime::spawn_blocking(move || {
            let library = app.state::<Library>();
            let Target { width, fps } = request.target;
            let outcome =
                library.optimize_cancellable(request.id, width, fps, Some(&worker_cancel));
            let _ = sender.send(outcome);
        });
        Self {
            request,
            cancel,
            result,
        }
    }

    pub fn poll(&self) -> Option<Result<()>> {
        match self.result.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Disconnected) => Some(Err(Error::Internal)),
            Err(TryRecvError::Empty) => None,
        }
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn was_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

impl Drop for Encode {
    fn drop(&mut self) {
        self.cancel();
    }
}

pub fn cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|signal| signal.load(Ordering::Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_both_video_dimensions_and_frame_rate() {
        assert!(BALANCED.fits(1920, 1080, Some(23.976)));
        assert!(!BALANCED.fits(3440, 1440, Some(24.0)));
        assert!(!BALANCED.fits(1080, 1920, Some(24.0)));
        assert!(!BALANCED.fits(1280, 720, Some(60.0)));
        assert!(!ECO.fits(1280, 720, None));
        assert!(ECO_SOFTWARE.fits(960, 540, Some(15.0)));
    }
}
