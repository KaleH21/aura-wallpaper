use crate::error::{Error, Result};
use serde::Serialize;
use windows::{
    core::{w, PCWSTR},
    Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
};

#[derive(Clone, Serialize)]
pub struct Provider {
    id: &'static str,
    name: &'static str,
    url: &'static str,
}

const PROVIDERS: &[Provider] = &[
    Provider {
        id: "pexels",
        name: "Pexels Videos",
        url: "https://www.pexels.com/videos/",
    },
    Provider {
        id: "pixabay",
        name: "Pixabay Videos",
        url: "https://pixabay.com/videos/",
    },
    Provider {
        id: "mixkit",
        name: "Mixkit",
        url: "https://mixkit.co/",
    },
    Provider {
        id: "unsplash",
        name: "Unsplash",
        url: "https://unsplash.com/",
    },
    Provider {
        id: "commons",
        name: "Wikimedia Commons",
        url: "https://commons.wikimedia.org/",
    },
    Provider {
        id: "nasa",
        name: "NASA Media",
        url: "https://images.nasa.gov/",
    },
    Provider {
        id: "moewalls",
        name: "MoeWalls",
        url: "https://moewalls.com/",
    },
    Provider {
        id: "motionbgs",
        name: "MotionBGs",
        url: "https://motionbgs.com/",
    },
];

#[tauri::command]
pub fn list_providers() -> Vec<Provider> {
    PROVIDERS.to_vec()
}

#[tauri::command]
pub fn open_provider(id: String) -> Result<()> {
    let provider = PROVIDERS
        .iter()
        .find(|provider| provider.id == id)
        .ok_or(Error::InvalidInput)?;
    open_in_browser(provider.url)
}

pub(crate) fn open_in_browser(url: &str) -> Result<()> {
    let target: Vec<_> = url.encode_utf16().chain([0]).collect();
    // The callers construct the HTTPS URL from an allowlisted destination.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err(Error::Internal);
    }
    Ok(())
}
