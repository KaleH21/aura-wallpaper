use crate::music::{Action, Music, Snapshot, Status};
use std::{cell::RefCell, path::PathBuf};
use tauri::{
    menu::{MenuItem, Submenu},
    AppHandle, Manager,
};
use windows::{
    core::{factory, HSTRING},
    Foundation::{TypedEventHandler, Uri},
    Media::{
        MediaPlaybackStatus, MediaPlaybackType, SystemMediaTransportControls,
        SystemMediaTransportControlsButton as Button,
        SystemMediaTransportControlsButtonPressedEventArgs,
    },
    Storage::Streams::RandomAccessStreamReference,
    Win32::System::WinRT::ISystemMediaTransportControlsInterop,
};

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
    static SMTC: RefCell<Option<Controls>> = const { RefCell::new(None) };
}

struct Tray {
    title: MenuItem<tauri::Wry>,
    toggle: MenuItem<tauri::Wry>,
    previous: MenuItem<tauri::Wry>,
    next: MenuItem<tauri::Wry>,
    stop: MenuItem<tauri::Wry>,
}

fn vietnamese(app: &AppHandle) -> bool {
    let language = app
        .state::<crate::Library>()
        .setting("language")
        .ok()
        .flatten();
    language.as_deref() == Some("vi")
        || (language.as_deref().unwrap_or_default().is_empty() && system_vietnamese())
}

fn system_vietnamese() -> bool {
    use windows::Win32::Globalization::GetUserDefaultUILanguage;
    // The call reads the current user's language and has no arguments.
    unsafe { GetUserDefaultUILanguage() & 0x3ff == 0x2a }
}

pub fn tray(app: &AppHandle) -> tauri::Result<Submenu<tauri::Wry>> {
    let vi = vietnamese(app);
    let title = MenuItem::with_id(
        app,
        "music-title",
        if vi {
            "Chưa phát nhạc"
        } else {
            "Nothing playing"
        },
        false,
        None::<&str>,
    )?;
    let toggle = MenuItem::with_id(
        app,
        "music-toggle",
        if vi { "Phát" } else { "Play" },
        false,
        None::<&str>,
    )?;
    let previous = MenuItem::with_id(
        app,
        "music-previous",
        if vi {
            "Bài trước"
        } else {
            "Previous track"
        },
        false,
        None::<&str>,
    )?;
    let next = MenuItem::with_id(
        app,
        "music-next",
        if vi { "Bài tiếp" } else { "Next track" },
        false,
        None::<&str>,
    )?;
    let stop = MenuItem::with_id(
        app,
        "music-stop",
        if vi { "Dừng nhạc" } else { "Stop music" },
        false,
        None::<&str>,
    )?;
    let mini = MenuItem::with_id(
        app,
        "music-mini",
        if vi {
            "Mở trình phát thu nhỏ"
        } else {
            "Open mini player"
        },
        true,
        None::<&str>,
    )?;
    let menu = Submenu::with_items(
        app,
        if vi { "Nhạc" } else { "Music" },
        true,
        &[&title, &toggle, &previous, &next, &stop, &mini],
    )?;
    TRAY.replace(Some(Tray {
        title,
        toggle,
        previous,
        next,
        stop,
    }));
    Ok(menu)
}

struct Controls {
    transport: SystemMediaTransportControls,
    token: i64,
    displayed: Option<(i64, String, Option<PathBuf>)>,
}

impl Controls {
    fn create(app: AppHandle) -> windows::core::Result<Self> {
        let window = crate::system_events::window().ok_or_else(windows::core::Error::from_win32)?;
        let factory =
            factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
        // The native HWND stays valid until the UI thread releases this adapter on shutdown.
        let transport: SystemMediaTransportControls = unsafe { factory.GetForWindow(window)? };
        transport.SetIsPlayEnabled(true)?;
        transport.SetIsPauseEnabled(true)?;
        transport.SetIsStopEnabled(true)?;
        let token = transport.ButtonPressed(&TypedEventHandler::<
            SystemMediaTransportControls,
            SystemMediaTransportControlsButtonPressedEventArgs,
        >::new(move |_, args| {
            let Some(args) = args.as_ref() else {
                return Ok(());
            };
            let action = match args.Button()? {
                Button::Play => Action::Play,
                Button::Pause => Action::Pause,
                Button::Next => Action::Next,
                Button::Previous => Action::Previous,
                Button::Stop => Action::Stop,
                _ => return Ok(()),
            };
            if let Some(music) = app.try_state::<Music>() {
                let _ = music.dispatch(action);
            }
            Ok(())
        }))?;
        Ok(Self {
            transport,
            token,
            displayed: None,
        })
    }

    fn update(&mut self, state: &Snapshot) -> windows::core::Result<()> {
        let Some(track) = &state.track else {
            return Ok(());
        };
        let key = (track.id, track.title.clone(), track.cover.clone());
        if self.displayed.as_ref() != Some(&key) {
            let updater = self.transport.DisplayUpdater()?;
            updater.ClearAll()?;
            updater.SetType(MediaPlaybackType::Music)?;
            let properties = updater.MusicProperties()?;
            properties.SetTitle(&HSTRING::from(&track.title))?;
            properties.SetArtist(&HSTRING::from(track.artist.as_deref().unwrap_or_default()))?;
            if let Some(cover) = track
                .cover
                .as_ref()
                .and_then(|path| tauri::Url::from_file_path(path).ok())
            {
                if let Ok(reference) = Uri::CreateUri(&HSTRING::from(cover.as_str()))
                    .and_then(|uri| RandomAccessStreamReference::CreateFromUri(&uri))
                {
                    let _ = updater.SetThumbnail(&reference);
                }
            }
            updater.Update()?;
            self.displayed = Some(key);
        }
        self.transport.SetIsNextEnabled(state.can_next)?;
        self.transport.SetIsPreviousEnabled(state.can_previous)?;
        self.transport.SetPlaybackStatus(match state.status {
            Status::Playing => MediaPlaybackStatus::Playing,
            Status::Paused => MediaPlaybackStatus::Paused,
            Status::Loading => MediaPlaybackStatus::Changing,
            Status::Stopped => MediaPlaybackStatus::Stopped,
        })?;
        self.transport.SetIsEnabled(true)
    }
}

impl Drop for Controls {
    fn drop(&mut self) {
        let _ = self.transport.RemoveButtonPressed(self.token);
        let _ = self
            .transport
            .SetPlaybackStatus(MediaPlaybackStatus::Stopped);
        let _ = self.transport.SetIsEnabled(false);
        if let Ok(updater) = self.transport.DisplayUpdater() {
            let _ = updater.ClearAll();
        }
    }
}

pub fn update(app: &AppHandle, snapshot: &Snapshot) {
    let vi = vietnamese(app);
    TRAY.with_borrow(|tray| {
        if let Some(tray) = tray {
            let title = snapshot.track.as_ref().map(|track| {
                track
                    .title
                    .chars()
                    .take(72)
                    .collect::<String>()
                    .replace('&', "&&")
            });
            let _ = tray.title.set_text(title.as_deref().unwrap_or(if vi {
                "Chưa phát nhạc"
            } else {
                "Nothing playing"
            }));
            let playing = matches!(snapshot.status, Status::Loading | Status::Playing);
            let _ = tray.toggle.set_text(match (vi, playing) {
                (true, true) => "Tạm dừng",
                (true, false) => "Phát",
                (false, true) => "Pause",
                _ => "Play",
            });
            let _ = tray.toggle.set_enabled(snapshot.track.is_some());
            let _ = tray.previous.set_enabled(snapshot.can_previous);
            let _ = tray.next.set_enabled(snapshot.can_next);
            let _ = tray.stop.set_enabled(snapshot.status != Status::Stopped);
        }
    });
    SMTC.with_borrow_mut(|controls| {
        if snapshot.status == Status::Stopped {
            controls.take();
            return;
        }
        // Register only after MPV loads a track. A failed registration leaves tray controls available.
        if controls.is_none() && snapshot.status != Status::Loading {
            *controls = Controls::create(app.clone()).ok();
        }
        if let Some(controls) = controls {
            let _ = controls.update(snapshot);
        }
    });
}

pub fn shutdown() {
    SMTC.replace(None);
}
