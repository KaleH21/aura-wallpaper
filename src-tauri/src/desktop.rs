use crate::error::{Error, Result};
use serde::Serialize;
use std::path::Path;
use windows::{
    core::{w, BOOL, PCWSTR},
    Win32::{
        Foundation::{HWND, LPARAM, RECT, WPARAM},
        Graphics::Gdi::{
            EnumDisplayMonitors, GetMonitorInfoW, MapWindowPoints, HDC, HMONITOR, MONITORINFO,
            MONITORINFOEXW,
        },
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
            COINIT_APARTMENTTHREADED,
        },
        UI::{
            Shell::{
                DesktopWallpaper, IDesktopWallpaper, DESKTOP_WALLPAPER_POSITION, DWPOS_CENTER,
                DWPOS_FILL, DWPOS_FIT, DWPOS_SPAN, DWPOS_STRETCH,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DestroyWindow, EnumWindows, FindWindowExW, FindWindowW,
                GetClientRect, GetForegroundWindow, GetWindowRect, IsWindow, SendMessageTimeoutW,
                SystemParametersInfoW, SMTO_ABORTIFHUNG, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
                SPI_SETDESKWALLPAPER, WS_CHILD, WS_DISABLED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
                WS_EX_TRANSPARENT, WS_VISIBLE,
            },
        },
    },
};

struct Com;
impl Com {
    fn init() -> Result<Self> {
        // Each caller owns its own COM apartment and releases it on the same thread.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
        Ok(Self)
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn api() -> Result<IDesktopWallpaper> {
    // The calling scope has initialized COM.
    Ok(unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)? })
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Monitor {
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub primary: bool,
}

fn wallpaper_monitors() -> Result<Vec<Monitor>> {
    let _com = Com::init()?;
    let desktop = api()?;
    let mut monitors = Vec::new();
    // IDesktopWallpaper owns the enumeration. Its returned strings use CoTaskMemAlloc.
    unsafe {
        for index in 0..desktop.GetMonitorDevicePathCount()? {
            let Ok(id) = desktop.GetMonitorDevicePathAt(index) else {
                continue;
            };
            let rect = desktop.GetMonitorRECT(PCWSTR(id.0));
            let name = id.to_string().map_err(|_| Error::Internal);
            CoTaskMemFree(Some(id.0.cast()));
            let Ok(rect) = rect else { continue };
            monitors.push(Monitor {
                id: name?,
                x: rect.left,
                y: rect.top,
                width: rect.right - rect.left,
                height: rect.bottom - rect.top,
                primary: rect.left == 0 && rect.top == 0,
            });
        }
    }
    Ok(monitors)
}

pub fn monitors() -> Result<Vec<Monitor>> {
    if let Ok(monitors) = wallpaper_monitors() {
        if !monitors.is_empty() {
            return Ok(monitors);
        }
    }
    unsafe extern "system" fn monitor_info(
        display: HMONITOR,
        _: HDC,
        _: *mut RECT,
        data: LPARAM,
    ) -> BOOL {
        let mut value = MONITORINFOEXW::default();
        value.monitorInfo.cbSize = std::mem::size_of_val(&value) as u32;
        // The callback and its vector borrow last only through synchronous enumeration.
        unsafe {
            if GetMonitorInfoW(
                display,
                (&mut value as *mut MONITORINFOEXW).cast::<MONITORINFO>(),
            )
            .as_bool()
            {
                let output = &mut *(data.0 as *mut Vec<Monitor>);
                let rect = value.monitorInfo.rcMonitor;
                let end = value
                    .szDevice
                    .iter()
                    .position(|value| *value == 0)
                    .unwrap_or(value.szDevice.len());
                output.push(Monitor {
                    id: String::from_utf16_lossy(&value.szDevice[..end]),
                    x: rect.left,
                    y: rect.top,
                    width: rect.right - rect.left,
                    height: rect.bottom - rect.top,
                    primary: value.monitorInfo.dwFlags & 1 != 0,
                });
            }
        }
        BOOL(1)
    }
    let mut monitors = Vec::new();
    let enumerated = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(monitor_info),
            LPARAM((&mut monitors as *mut Vec<Monitor>) as isize),
        )
    };
    if !enumerated.as_bool() || monitors.is_empty() {
        return Err(Error::DesktopUnavailable);
    }
    Ok(monitors)
}

pub fn position(value: &str) -> Result<DESKTOP_WALLPAPER_POSITION> {
    Ok(match value {
        "fill" => DWPOS_FILL,
        "fit" => DWPOS_FIT,
        "stretch" => DWPOS_STRETCH,
        "center" => DWPOS_CENTER,
        "span" => DWPOS_SPAN,
        _ => return Err(Error::InvalidInput),
    })
}

pub fn apply(path: &Path, monitor: &str, mode: &str) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let position = position(mode)?;
    let mut file: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let result = (|| {
        let _com = Com::init()?;
        let desktop = api()?;
        let device = wide(monitor);
        let device = if monitor.is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(device.as_ptr())
        };
        // The strings remain alive for both synchronous COM calls.
        unsafe {
            desktop.SetPosition(position)?;
            desktop.SetWallpaper(device, PCWSTR(file.as_ptr()))?;
        }
        Ok(())
    })();
    if result.is_ok()
        || (!monitor.is_empty()
            && !monitors().is_ok_and(|items| items.len() == 1 && items[0].id == monitor))
    {
        return result;
    }
    // Legacy Windows wallpaper API provides a single wallpaper when COM is unavailable.
    let desktop = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey_with_flags(r"Control Panel\Desktop", winreg::enums::KEY_SET_VALUE)?;
    let style = match mode {
        "fill" => "10",
        "fit" => "6",
        "stretch" => "2",
        "span" => "22",
        _ => "0",
    };
    desktop.set_value("WallpaperStyle", &style)?;
    desktop.set_value("TileWallpaper", &"0")?;
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(file.as_mut_ptr().cast()),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )?;
    }
    Ok(())
}

fn worker() -> Result<HWND> {
    struct Search {
        host: Option<HWND>,
    }
    unsafe extern "system" fn inspect(hwnd: HWND, param: LPARAM) -> BOOL {
        // LPARAM is borrowed only during synchronous EnumWindows.
        let search = unsafe { &mut *(param.0 as *mut Search) };
        if unsafe { FindWindowExW(Some(hwnd), None, w!("SHELLDLL_DefView"), PCWSTR::null()) }
            .is_ok()
        {
            // Some Explorer versions nest WorkerW alongside DefView under Progman.
            // Older layouts use the next top-level WorkerW behind DefView.
            search.host = unsafe { FindWindowExW(Some(hwnd), None, w!("WorkerW"), PCWSTR::null()) }
                .or_else(|_| unsafe {
                    FindWindowExW(None, Some(hwnd), w!("WorkerW"), PCWSTR::null())
                })
                .ok();
            return BOOL(0);
        }
        BOOL(1)
    }
    // Explorer handles are borrowed and can become invalid at any time.
    unsafe {
        let progman =
            FindWindowW(w!("Progman"), PCWSTR::null()).map_err(|_| Error::DesktopUnavailable)?;
        SendMessageTimeoutW(
            progman,
            0x052C,
            WPARAM(0xD),
            LPARAM(1),
            SMTO_ABORTIFHUNG,
            500,
            None,
        );
        let mut search = Search { host: None };
        let _ = EnumWindows(Some(inspect), LPARAM((&mut search as *mut Search) as isize));
        search
            .host
            .filter(|host| IsWindow(Some(*host)).as_bool())
            .ok_or(Error::DesktopUnavailable)
    }
}

pub struct Host {
    hwnd: HWND,
    parent: HWND,
}

impl Host {
    pub fn create(monitor: &Monitor) -> Result<Self> {
        let parent = worker()?;
        // Create a disabled native child on the event-loop thread, with no focus or taskbar presence.
        unsafe {
            use windows::Win32::Foundation::POINT;
            let mut origin = [POINT {
                x: monitor.x,
                y: monitor.y,
            }];
            MapWindowPoints(None, Some(parent), &mut origin);
            let mut bounds = RECT::default();
            GetClientRect(parent, &mut bounds).map_err(|_| Error::DesktopUnavailable)?;
            if origin[0].x < bounds.left
                || origin[0].y < bounds.top
                || origin[0].x + monitor.width > bounds.right
                || origin[0].y + monitor.height > bounds.bottom
            {
                return Err(Error::DesktopUnavailable);
            }
            let child = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT,
                w!("STATIC"),
                w!("AuraWallpaper surface"),
                WS_CHILD | WS_VISIBLE | WS_DISABLED,
                origin[0].x,
                origin[0].y,
                monitor.width,
                monitor.height,
                Some(parent),
                None,
                None,
                None,
            )?;
            Ok(Self {
                hwnd: child,
                parent,
            })
        }
    }

    pub fn id(&self) -> usize {
        self.hwnd.0 as usize
    }

    pub fn healthy(&self) -> bool {
        unsafe { IsWindow(Some(self.hwnd)).as_bool() && IsWindow(Some(self.parent)).as_bool() }
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        if self.healthy() {
            // Host is created and destroyed on Tauri's event-loop thread.
            let _ = unsafe { DestroyWindow(self.hwnd) };
        }
    }
}

pub fn foreground_covers(monitor: &Monitor) -> bool {
    let mut rect = RECT::default();
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() {
            return false;
        }
        let mut name = [0u16; 64];
        let len = windows::Win32::UI::WindowsAndMessaging::GetClassNameW(hwnd, &mut name);
        let name = String::from_utf16_lossy(&name[..len.max(0) as usize]);
        if matches!(name.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
            return false;
        }
        GetWindowRect(hwnd, &mut rect).is_ok()
            && rect.left <= monitor.x
            && rect.top <= monitor.y
            && rect.right >= monitor.x + monitor.width
            && rect.bottom >= monitor.y + monitor.height
    }
}
