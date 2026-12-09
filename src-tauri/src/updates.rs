use serde::Serialize;
use std::time::Duration;
use tauri::{async_runtime::Mutex, AppHandle, State};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub struct InstallLock(Mutex<()>);

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum UpdateStatus {
    Disabled,
    Current,
    Available { version: String },
}

fn enabled(app: &AppHandle) -> bool {
    app.config().plugins.0.get("updater").is_some_and(|config| {
        config["pubkey"]
            .as_str()
            .is_some_and(|key| !key.trim().is_empty())
            && config["endpoints"]
                .as_array()
                .is_some_and(|urls| !urls.is_empty())
    })
}

async fn fetch(app: &AppHandle) -> tauri_plugin_updater::Result<Option<Update>> {
    app.updater_builder()
        .timeout(Duration::from_secs(12))
        .build()?
        .check()
        .await
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<UpdateStatus, &'static str> {
    if !enabled(&app) {
        return Ok(UpdateStatus::Disabled);
    }
    match fetch(&app).await.map_err(|_| "UPDATE_CHECK_FAILED")? {
        Some(update) => Ok(UpdateStatus::Available {
            version: update.version,
        }),
        None => Ok(UpdateStatus::Current),
    }
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    version: String,
    lock: State<'_, InstallLock>,
) -> Result<(), &'static str> {
    if !enabled(&app) {
        return Err("UPDATE_DISABLED");
    }
    let _install = lock.0.try_lock().map_err(|_| "UPDATE_IN_PROGRESS")?;
    let mut update = fetch(&app)
        .await
        .map_err(|_| "UPDATE_CHECK_FAILED")?
        .filter(|update| update.version == version)
        .ok_or("UPDATE_CHANGED")?;
    if update.download_url.scheme() != "https" {
        return Err("UPDATE_INSTALL_FAILED");
    }
    update.timeout = Some(Duration::from_secs(300));
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|_| "UPDATE_INSTALL_FAILED")?;
    Ok(())
}
