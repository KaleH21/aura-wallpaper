use crate::{error::Result, player::Session};
use std::cell::{Cell, RefCell};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        System::{
            LibraryLoader::GetModuleHandleW,
            Power::{
                RegisterPowerSettingNotification, UnregisterPowerSettingNotification, HPOWERNOTIFY,
                POWERBROADCAST_SETTING,
            },
            RemoteDesktop::{
                WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
                NOTIFY_FOR_THIS_SESSION,
            },
            SystemServices::GUID_CONSOLE_DISPLAY_STATE,
        },
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, UnregisterClassW,
            DEVICE_NOTIFY_WINDOW_HANDLE, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND,
            PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE, WINDOW_EX_STYLE, WM_DISPLAYCHANGE,
            WM_POWERBROADCAST, WM_WTSSESSION_CHANGE, WNDCLASSW, WS_POPUP, WTS_SESSION_LOCK,
            WTS_SESSION_UNLOCK,
        },
    },
};

const CLASS: PCWSTR = w!("AuraWallpaperSystemEvents");

thread_local! {
    static LISTENER: RefCell<Option<Listener>> = const { RefCell::new(None) };
    static LOCKED: Cell<bool> = const { Cell::new(false) };
    static SUSPENDED: Cell<bool> = const { Cell::new(false) };
    static DISPLAY_OFF: Cell<bool> = const { Cell::new(false) };
    static DISPLAYS_CHANGED: Cell<bool> = const { Cell::new(false) };
}

struct Listener {
    target: HWND,
    instance: HINSTANCE,
    power: Option<HPOWERNOTIFY>,
    session: bool,
}
impl Drop for Listener {
    fn drop(&mut self) {
        // The same UI thread owns and destroys the window and notification registrations.
        unsafe {
            if let Some(power) = self.power {
                let _ = UnregisterPowerSettingNotification(power);
            }
            if self.session {
                let _ = WTSUnRegisterSessionNotification(self.target);
            }
            let _ = DestroyWindow(self.target);
            let _ = UnregisterClassW(CLASS, Some(self.instance));
        }
    }
}

unsafe extern "system" fn receive(
    hwnd: HWND,
    message: u32,
    param: WPARAM,
    data: LPARAM,
) -> LRESULT {
    let reason = param.0 as u32;
    match (message, reason) {
        (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK) => LOCKED.set(true),
        (WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK) => LOCKED.set(false),
        (WM_POWERBROADCAST, PBT_APMSUSPEND) => SUSPENDED.set(true),
        (WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND) => {
            SUSPENDED.set(false);
            DISPLAYS_CHANGED.set(true);
        }
        (WM_POWERBROADCAST, PBT_POWERSETTINGCHANGE) if data.0 != 0 => {
            // Windows supplies a valid POWERBROADCAST_SETTING for this message.
            let setting = unsafe { &*(data.0 as *const POWERBROADCAST_SETTING) };
            if setting.PowerSetting == GUID_CONSOLE_DISPLAY_STATE && setting.DataLength >= 4 {
                DISPLAY_OFF.set(setting.Data[0] == 0);
            }
        }
        (WM_DISPLAYCHANGE, _) => DISPLAYS_CHANGED.set(true),
        _ => return unsafe { DefWindowProcW(hwnd, message, param, data) },
    }
    if blocked() {
        // Avoid reentering playback state when Windows dispatches a nested message.
        crate::LIVE.with(|sessions| {
            if let Ok(mut sessions) = sessions.try_borrow_mut() {
                sessions.iter_mut().for_each(Session::release);
            }
        });
    }
    LRESULT(1)
}

pub fn listen() -> Result<()> {
    // A hidden top-level window receives broadcasts independently of the WebView lifecycle.
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(PCWSTR::null())?.0);
        let class = WNDCLASSW {
            hInstance: instance,
            lpszClassName: CLASS,
            lpfnWndProc: Some(receive),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::from_win32().into());
        }
        let target = match CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
            PCWSTR::null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        ) {
            Ok(target) => target,
            Err(error) => {
                let _ = UnregisterClassW(CLASS, Some(instance));
                return Err(error.into());
            }
        };
        let power = RegisterPowerSettingNotification(
            HANDLE(target.0),
            &GUID_CONSOLE_DISPLAY_STATE,
            DEVICE_NOTIFY_WINDOW_HANDLE,
        )
        .ok();
        let session = WTSRegisterSessionNotification(target, NOTIFY_FOR_THIS_SESSION).is_ok();
        LISTENER.replace(Some(Listener {
            target,
            instance,
            power,
            session,
        }));
    }
    Ok(())
}

pub fn blocked() -> bool {
    LOCKED.get() || SUSPENDED.get() || DISPLAY_OFF.get()
}
pub fn displays_changed() -> bool {
    DISPLAYS_CHANGED.replace(false)
}
pub fn stop() {
    LISTENER.replace(None);
}

pub fn window() -> Option<HWND> {
    LISTENER.with_borrow(|listener| listener.as_ref().map(|listener| listener.target))
}
