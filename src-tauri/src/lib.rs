mod daynight;
mod desktop;
mod discover;
mod download;
mod error;
mod library;
mod lock_screen;
mod media;
mod metrics;
mod music;
mod music_library;
mod music_process;
mod music_windows;
mod player;
mod playlist;
mod samples;
mod schedule;
mod startup;
mod system_events;
mod updates;
mod variants;
mod youtube;

use desktop::Monitor;
use error::{Error, Result};
use library::{Library, Wallpaper};
use player::{Desired, Session, Status};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};
use tauri::{
    AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};
use variants::{Encode, Request, Target};

thread_local! {
    // The native surfaces belong exclusively to the Windows event-loop thread.
    static LIVE: RefCell<Vec<Session>> = const { RefCell::new(Vec::new()) };
    static ENCODE: RefCell<Option<Encode>> = const { RefCell::new(None) };
}

#[derive(Default)]
struct Controls {
    paused: AtomicBool,
    game: AtomicBool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Playback {
    id: i64,
    monitor: String,
    status: Status,
    pid: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Dashboard {
    sessions: Vec<Playback>,
    profile: String,
    game: bool,
    paused: bool,
    #[serde(flatten)]
    metrics: metrics::Metrics,
    battery: bool,
    target: Target,
}

#[tauri::command]
fn list_wallpapers(
    library: State<'_, Library>,
    query: String,
    filter: String,
    category: String,
    page: u32,
    sort: String,
) -> Result<Vec<Wallpaper>> {
    library.list(&query, &filter, &category, page, &sort)
}

#[tauri::command]
fn favorite(library: State<'_, Library>, id: i64, enabled: bool) -> Result<()> {
    library.favorite(id, enabled)
}

#[tauri::command]
async fn pick_wallpapers(app: AppHandle) -> Result<Vec<Wallpaper>> {
    tauri::async_runtime::spawn_blocking(move || {
        let files = rfd::FileDialog::new()
            .add_filter(
                "Media",
                &[
                    "jpg", "jpeg", "png", "webp", "bmp", "mp4", "webm", "mkv", "mov", "gif",
                ],
            )
            .pick_files();
        import_files(&app, files.unwrap_or_default())
    })
    .await
    .map_err(|_| Error::Internal)?
}

fn import_files(app: &AppHandle, paths: Vec<PathBuf>) -> Result<Vec<Wallpaper>> {
    if paths.len() > 128 {
        return Err(Error::InvalidInput);
    }
    let library = app.state::<Library>();
    let mut items = Vec::new();
    let mut failure = None;
    for path in paths {
        match library.import(&path) {
            Ok(item) => items.push(item),
            Err(error) => failure = Some(error),
        }
    }
    if !items.is_empty() {
        let _ = app.emit("library-changed", ());
    }
    match failure {
        Some(error) => Err(error),
        None => Ok(items),
    }
}

#[tauri::command]
fn list_downloads(library: State<'_, Library>) -> Result<Vec<download::Transfer>> {
    download::list(&library)
}

#[tauri::command]
fn enqueue_download(
    library: State<'_, Library>,
    queue: State<'_, download::Queue>,
    url: String,
) -> Result<i64> {
    queue.enqueue(&library, &url)
}

#[tauri::command]
fn download_action(
    library: State<'_, Library>,
    queue: State<'_, download::Queue>,
    id: i64,
    action: String,
) -> Result<()> {
    match action.as_str() {
        "retry" => queue.retry(&library, id),
        "cancel" => queue.cancel(&library, id),
        _ => Err(Error::InvalidInput),
    }
}

#[tauri::command]
fn day_night(library: State<'_, Library>) -> Result<daynight::Config> {
    daynight::load(&library)
}

#[tauri::command]
fn save_day_night(library: State<'_, Library>, config: daynight::Config) -> Result<()> {
    daynight::save(&library, config)
}

#[tauri::command]
fn list_playlists(library: State<'_, Library>) -> Result<Vec<playlist::Playlist>> {
    playlist::list(&library)
}

#[tauri::command]
fn save_playlist(library: State<'_, Library>, playlist: playlist::Playlist) -> Result<i64> {
    let id = playlist::save(&library, playlist)?;
    schedule::refresh(&library)?;
    Ok(id)
}

#[tauri::command]
fn remove_playlist(library: State<'_, Library>, id: i64) -> Result<()> {
    playlist::remove(&library, id)?;
    schedule::refresh(&library)
}

#[tauri::command]
fn apply_playlist(app: AppHandle, id: i64) -> Result<()> {
    let library = app.state::<Library>();
    let first = playlist::next(&library, id, None)?.ok_or(Error::NotFound)?;
    apply(&app, first, "", "fill", true)?;
    schedule::applied(id, first);
    Ok(())
}

#[tauri::command]
fn list_monitors() -> Result<Vec<Monitor>> {
    desktop::monitors()
}

fn profile(library: &Library) -> Result<String> {
    Ok(library
        .setting("profile")?
        .unwrap_or_else(|| "balanced".to_owned()))
}

fn limits(library: &Library, profile: &str) -> Result<Target> {
    Ok(match profile {
        "eco" => variants::ECO,
        "quality" => Target {
            width: 2560,
            fps: 60,
        },
        "custom" => library
            .setting("custom_target")?
            .and_then(|value| serde_json::from_str(&value).ok())
            .unwrap_or(Target {
                width: 1920,
                fps: 30,
            }),
        _ => variants::BALANCED,
    })
}

#[tauri::command]
fn set_custom_target(app: AppHandle, target: Target) -> Result<()> {
    if !matches!(target.width, 1280 | 1920 | 2560 | 3840)
        || !matches!(target.fps, 15 | 24 | 30 | 60)
    {
        return Err(Error::InvalidInput);
    }
    app.state::<Library>().put_setting(
        "custom_target",
        &serde_json::to_string(&target).map_err(|_| Error::Internal)?,
    )?;
    set_profile(app, "custom".to_owned())
}

fn apply(app: &AppHandle, id: i64, monitor: &str, scaling: &str, record: bool) -> Result<()> {
    desktop::position(scaling)?;
    let library = app.state::<Library>();
    let wallpaper = library.get(id)?;
    let fallback = library.fallback(id)?;
    if !wallpaper.file_path.is_file() || !fallback.is_file() {
        return Err(Error::NotFound);
    }
    let displays = desktop::monitors()?;
    let displays: Vec<_> = displays
        .into_iter()
        .filter(|display| monitor.is_empty() || display.id == monitor)
        .collect();
    if displays.is_empty() {
        return Err(Error::NotFound);
    }
    if wallpaper.kind == "live" {
        if scaling == "span" {
            return Err(Error::InvalidInput);
        }
        media::tool(library.tools(), "mpv")?;
    }
    desktop::apply(&fallback, monitor, scaling)?;
    if record {
        library.record_apply(id, monitor, scaling)?;
    }
    LIVE.with_borrow_mut(|sessions| {
        sessions.retain(|session| !monitor.is_empty() && session.desired.monitor.id != monitor);
        if wallpaper.kind == "live" {
            for display in displays {
                sessions.push(Session::new(Desired {
                    id,
                    source: wallpaper.file_path.clone(),
                    dimensions: (wallpaper.width, wallpaper.height),
                    fps: wallpaper.fps,
                    fallback: fallback.clone(),
                    scaling: scaling.to_owned(),
                    target: display.id.clone(),
                    monitor: display,
                }));
            }
        }
    });
    let controls = app.state::<Controls>();
    controls.paused.store(false, Ordering::Relaxed);
    tick(app)
}

fn tick(app: &AppHandle) -> Result<()> {
    let failed_encode = ENCODE.with_borrow_mut(|slot| {
        let active = slot.as_ref()?;
        let completed = active.poll()?;
        let failed = (completed.is_err() && !active.was_cancelled()).then_some(active.request);
        slot.take();
        failed
    });
    if LIVE.with_borrow(Vec::is_empty) {
        drive_encode(app, &[]);
        return Ok(());
    }
    let library = app.state::<Library>();
    let controls = app.state::<Controls>();
    let name = profile(&library)?;
    let eco = name == "eco";
    let balanced = name == "balanced";
    let target = limits(&library, &name)?;
    let reconfigure = system_events::displays_changed();
    let available = if reconfigure {
        desktop::monitors().ok()
    } else {
        None
    };
    let paused = controls.paused.load(Ordering::Relaxed);
    let game = controls.game.load(Ordering::Relaxed);
    let mut pending = Vec::new();
    let result = LIVE.with_borrow_mut(|sessions| {
        if sessions.is_empty() {
            return Ok(());
        }
        let mut failure = None;
        if let Some(displays) = &available {
            sessions.retain_mut(|session| {
                let Some(display) = displays
                    .iter()
                    .find(|display| display.id == session.desired.monitor.id)
                else {
                    return false;
                };
                let old = &session.desired.monitor;
                if (old.x, old.y, old.width, old.height)
                    != (display.x, display.y, display.width, display.height)
                {
                    session.release();
                    session.desired.monitor = display.clone();
                }
                true
            });
        }
        for session in sessions {
            session.collect_decoder();
            let covered = desktop::foreground_covers(&session.desired.monitor);
            let covered_for = session.covered_for(covered, std::time::Instant::now());
            let policy = if balanced && covered_for >= std::time::Duration::from_secs(15) {
                player::Policy::Release
            } else {
                player::policy(paused, game || system_events::blocked(), covered, eco)
            };
            let target = match (session.software_decode, name.as_str()) {
                (true, "balanced") => variants::BALANCED_SOFTWARE,
                (true, "eco") => variants::ECO_SOFTWARE,
                _ => target,
            };
            let request = Request {
                id: session.desired.id,
                target,
            };
            if failed_encode == Some(request) {
                session.failed_variant = Some(target);
            }
            if policy == player::Policy::Play {
                let (width, height) = session.desired.dimensions;
                let source = if let Some(path) =
                    library.best_variant(request.id, target.width, target.fps)?
                {
                    Some(path)
                } else if target.fits(width, height, session.desired.fps) {
                    Some(session.desired.source.clone())
                } else {
                    None
                };
                if let Some(source) = source {
                    session.select_source(source);
                } else {
                    let failed = session.failed_variant == Some(target);
                    session.waiting_for_variant(failed);
                    if !failed && !pending.contains(&request) {
                        pending.push(request);
                    }
                }
            }
            if let Err(error) = session.tick(library.tools(), policy) {
                let _ = desktop::apply(
                    &session.desired.fallback,
                    &session.desired.target,
                    &session.desired.scaling,
                );
                failure = Some(error);
            }
        }
        failure.map_or(Ok(()), Err)
    });
    drive_encode(app, &pending);
    result
}

fn drive_encode(app: &AppHandle, pending: &[Request]) {
    ENCODE.with_borrow_mut(|slot| {
        if let Some(active) = slot.as_ref() {
            if !pending.contains(&active.request) {
                active.cancel();
            }
        } else if let Some(request) = pending.first() {
            *slot = Some(Encode::start(app.clone(), *request));
        }
    });
}

#[tauri::command]
fn apply_wallpaper(app: AppHandle, id: i64, monitor: String, scaling: String) -> Result<()> {
    apply(&app, id, &monitor, &scaling, true)
}

#[tauri::command]
async fn apply_lock_screen(app: AppHandle, id: i64) -> Result<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let picture = app.state::<Library>().fallback(id)?;
        lock_screen::apply(&picture)
    })
    .await
    .map_err(|_| Error::Internal)?
}

#[tauri::command]
fn restore_wallpaper(app: AppHandle, monitor: String) -> Result<()> {
    let (id, scaling) = app.state::<Library>().previous(&monitor)?;
    apply(&app, id, &monitor, &scaling, true)
}

#[tauri::command]
fn playback(app: AppHandle, action: String) -> Result<()> {
    let controls = app.state::<Controls>();
    match action.as_str() {
        "pause" => controls.paused.store(true, Ordering::Relaxed),
        "resume" => controls.paused.store(false, Ordering::Relaxed),
        "stop" => {
            LIVE.with_borrow_mut(|sessions| {
                for session in sessions.iter_mut() {
                    session.stop();
                }
                sessions.clear();
            });
            drive_encode(&app, &[]);
            return Ok(());
        }
        "game" => {
            controls.game.fetch_xor(true, Ordering::Relaxed);
        }
        _ => return Err(Error::InvalidInput),
    }
    tick(&app)
}

#[tauri::command]
fn set_profile(app: AppHandle, name: String) -> Result<()> {
    if !matches!(name.as_str(), "eco" | "balanced" | "quality" | "custom") {
        return Err(Error::InvalidInput);
    }
    let library = app.state::<Library>();
    library.put_setting("profile", &name)?;
    LIVE.with_borrow_mut(|sessions| {
        for session in sessions {
            session.change_profile();
        }
    });
    tick(&app)
}

#[tauri::command]
async fn wallpaper_preview(app: AppHandle, id: i64) -> Result<PathBuf> {
    tauri::async_runtime::spawn_blocking(move || app.state::<Library>().preview(id))
        .await
        .map_err(|_| Error::Internal)?
}

#[tauri::command]
async fn optimize_wallpaper(app: AppHandle, id: i64) -> Result<()> {
    if app.state::<Controls>().game.load(Ordering::Relaxed) {
        return Err(Error::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let library = app.state::<Library>();
        let Target { width, fps } = limits(&library, &profile(&library)?)?;
        library.optimize(id, width, fps)
    })
    .await
    .map_err(|_| Error::Internal)?
}

#[tauri::command]
fn dashboard(app: AppHandle) -> Result<Dashboard> {
    let controls = app.state::<Controls>();
    let sessions = LIVE.with_borrow(|items| {
        items
            .iter()
            .map(|session| Playback {
                id: session.desired.id,
                monitor: session.desired.target.clone(),
                status: session.status(),
                pid: session.player_id(),
            })
            .collect::<Vec<_>>()
    });
    let players = sessions
        .iter()
        .filter_map(|session| session.pid)
        .collect::<Vec<_>>();
    let metrics = metrics::sample(&players);
    let library = app.state::<Library>();
    let profile = profile(&library)?;
    let target = limits(&library, &profile)?;
    Ok(Dashboard {
        sessions,
        profile,
        target,
        metrics,
        paused: controls.paused.load(Ordering::Relaxed),
        game: controls.game.load(Ordering::Relaxed),
        battery: player::on_battery(),
    })
}

#[derive(Deserialize, Serialize)]
struct Preferences {
    theme: String,
    language: String,
    autostart: bool,
}

#[tauri::command]
fn preferences(library: State<'_, Library>) -> Result<Preferences> {
    Ok(Preferences {
        theme: library
            .setting("theme")?
            .unwrap_or_else(|| "dark".to_owned()),
        language: library.setting("language")?.unwrap_or_default(),
        autostart: startup::enabled()?,
    })
}

#[tauri::command]
fn save_preferences(library: State<'_, Library>, settings: Preferences) -> Result<()> {
    if !matches!(settings.theme.as_str(), "dark" | "light" | "system")
        || !matches!(settings.language.as_str(), "" | "en" | "vi")
    {
        return Err(Error::InvalidInput);
    }
    if startup::enabled()? != settings.autostart {
        startup::set(settings.autostart)?;
    }
    library.put_setting("theme", &settings.theme)?;
    library.put_setting("language", &settings.language)
}

fn show(app: &AppHandle) -> tauri::Result<()> {
    show_view(app, false)
}

fn show_view(app: &AppHandle, music: bool) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        window.show()?;
        window.unminimize()?;
        window.set_focus()?;
        if music {
            window.emit("open-music", ())?;
        }
    } else {
        let page = if music {
            "index.html?open-music"
        } else {
            "index.html"
        };
        let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::App(page.into()))
            .title("AuraWallpaper")
            .inner_size(1260.0, 820.0)
            .min_inner_size(760.0, 580.0)
            .center()
            .build()?;
        youtube::attach_identity(&window);
    }
    Ok(())
}

pub fn run() -> tauri::Result<()> {
    use tauri::{
        menu::{Menu, MenuItem},
        tray::TrayIconBuilder,
    };
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let _ = show(app);
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::InstallLock::default())
        .manage(Controls::default())
        .manage(youtube::EmbedReady::default())
        .invoke_handler(tauri::generate_handler![
            updates::check_update,
            updates::install_update,
            list_wallpapers,
            favorite,
            pick_wallpapers,
            list_monitors,
            apply_wallpaper,
            apply_lock_screen,
            restore_wallpaper,
            playback,
            optimize_wallpaper,
            wallpaper_preview,
            set_profile,
            set_custom_target,
            dashboard,
            preferences,
            save_preferences,
            day_night,
            save_day_night,
            list_playlists,
            save_playlist,
            remove_playlist,
            apply_playlist,
            list_downloads,
            enqueue_download,
            download_action,
            music::music_state,
            music::music_action,
            music::music_window,
            music_library::music_tracks,
            music_library::music_import,
            music_library::music_relink,
            music_library::music_playlists,
            music_library::music_playlist_edit,
            youtube::youtube_links,
            youtube::youtube_embed_ready,
            youtube::save_youtube_link,
            youtube::remove_youtube_link,
            youtube::open_youtube_link,
            discover::list_providers,
            discover::open_provider
        ])
        .setup(|app| {
            let paths = app.path();
            let root = if let Some(path) = std::env::var_os("AURAWALLPAPER_DATA_DIR") {
                std::fs::canonicalize(path)?
            } else {
                paths.app_local_data_dir()?
            };
            let tools = paths.resource_dir()?.join("tools");
            let library = Library::open(root.clone(), tools)?;
            app.asset_protocol_scope()
                .allow_directory(root.join("thumbs"), true)?;
            app.asset_protocol_scope()
                .allow_directory(root.join("previews"), false)?;
            app.asset_protocol_scope()
                .allow_directory(root.join("music-covers"), false)?;
            schedule::refresh(&library)?;
            daynight::reset(daynight::load(&library)?);
            app.manage(library);
            app.manage(music::Music::start(app.handle())?);
            app.manage(download::Queue::start(app.handle())?);
            let _ = system_events::listen();
            let handle = app.handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                if samples::seed(&handle.state::<Library>(), &root).is_ok() {
                    let _ = handle.emit("library-changed", ());
                }
            });
            let open = MenuItem::with_id(app, "open", "Open AuraWallpaper", true, None::<&str>)?;
            let close = MenuItem::with_id(
                app,
                "close",
                "Close window and keep playing",
                true,
                None::<&str>,
            )?;
            let pause = MenuItem::with_id(app, "pause", "Pause Wallpaper", true, None::<&str>)?;
            let resume = MenuItem::with_id(app, "resume", "Resume Wallpaper", true, None::<&str>)?;
            let stop = MenuItem::with_id(app, "stop", "Stop Wallpaper", true, None::<&str>)?;
            let previous =
                MenuItem::with_id(app, "previous", "Previous Wallpaper", true, None::<&str>)?;
            let game = MenuItem::with_id(app, "game", "Toggle Game Mode", true, None::<&str>)?;
            let eco = MenuItem::with_id(app, "eco", "Enable Eco Mode", true, None::<&str>)?;
            let next = MenuItem::with_id(app, "next", "Next Wallpaper", true, None::<&str>)?;
            let music_menu = music_windows::tray(app.handle())?;
            let exit = MenuItem::with_id(app, "exit", "Exit AuraWallpaper", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[
                    &open,
                    &close,
                    &music_menu,
                    &pause,
                    &resume,
                    &stop,
                    &previous,
                    &next,
                    &game,
                    &eco,
                    &exit,
                ],
            )?;
            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("AuraWallpaper")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "open" => {
                        let _ = show(app);
                    }
                    "close" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.close();
                        }
                    }
                    "pause" | "resume" | "stop" | "game" => {
                        let _ = playback(app.clone(), event.id().as_ref().to_owned());
                    }
                    "next" => {
                        let _ = schedule::advance(app, true);
                    }
                    "previous" => {
                        let _ = restore_wallpaper(app.clone(), String::new());
                    }
                    "eco" => {
                        let _ = set_profile(app.clone(), "eco".to_owned());
                    }
                    "music-mini" => {
                        let _ = music::show_mini(app);
                    }
                    "music-toggle" | "music-previous" | "music-next" | "music-stop" => {
                        use music::Action;
                        let action = match event.id().as_ref() {
                            "music-toggle" => Action::Toggle,
                            "music-previous" => Action::Previous,
                            "music-next" => Action::Next,
                            _ => Action::Stop,
                        };
                        let _ = app.state::<music::Music>().dispatch(action);
                    }
                    "exit" => {
                        LIVE.with_borrow_mut(Vec::clear);
                        app.exit(0);
                    }
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            music_windows::update(app.handle(), &app.state::<music::Music>().snapshot()?);
            if std::env::args().any(|arg| arg == "--background") {
                for (id, display, scaling) in app.state::<Library>().profiles()? {
                    let _ = apply(app.handle(), id, &display, &scaling, false);
                }
            } else {
                show(app.handle())?;
            }
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(2));
                let core = handle.clone();
                if handle
                    .run_on_main_thread(move || {
                        if !daynight::tick(&core) {
                            let _ = schedule::advance(&core, false);
                        }
                        let _ = tick(&core);
                    })
                    .is_err()
                {
                    break;
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if !matches!(window.label(), "main" | music::MINI) {
                return;
            }
            if window.label() == "main" && matches!(event, WindowEvent::Focused(false)) {
                let _ = window.emit("youtube-window-hidden", ());
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let handle = window.app_handle().clone();
                let window = window.clone();
                let _ = handle.run_on_main_thread(move || {
                    let _ = window.destroy();
                });
            }
            if let WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                if window.label() != "main" {
                    return;
                }
                let app = window.app_handle().clone();
                let paths = paths.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    if let Err(error) = import_files(&app, paths) {
                        let _ = app.emit("import-error", serde_json::json!(error));
                    }
                });
            }
        })
        .build(tauri::generate_context!())?;

    app.run(|app, event| match event {
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        RunEvent::Exit => {
            app.state::<music::Music>().shutdown();
            music_windows::shutdown();
            app.state::<download::Queue>().stop();
            system_events::stop();
            ENCODE.with_borrow_mut(Option::take);
            LIVE.with_borrow_mut(Vec::clear);
        }
        _ => {}
    });
    Ok(())
}
