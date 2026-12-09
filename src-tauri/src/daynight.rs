use crate::{
    apply,
    error::{Error, Result},
    library::Library,
};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use tauri::{AppHandle, Manager};
use windows::Win32::System::SystemInformation::GetLocalTime;

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Period {
    pub minute: u16,
    pub wallpaper_id: i64,
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct Config {
    pub enabled: bool,
    pub periods: Vec<Period>,
}

thread_local! {
    static SCHEDULE: RefCell<(Config, Option<i64>)> = RefCell::new((Config::default(), None));
}

pub fn load(library: &Library) -> Result<Config> {
    library
        .setting("day_night")?
        .map(|saved| serde_json::from_str(&saved).map_err(|_| Error::Internal))
        .unwrap_or_else(|| Ok(Config::default()))
}

pub fn reset(config: Config) {
    SCHEDULE.replace((config, None));
}

pub fn save(library: &Library, config: Config) -> Result<()> {
    if config.periods.len() != 4 || config.periods.iter().any(|period| period.minute >= 1440) {
        return Err(Error::InvalidInput);
    }
    let mut minutes: Vec<_> = config.periods.iter().map(|period| period.minute).collect();
    minutes.sort_unstable();
    minutes.dedup();
    if minutes.len() != config.periods.len() {
        return Err(Error::InvalidInput);
    }
    for period in &config.periods {
        library.get(period.wallpaper_id)?;
    }
    library.put_setting(
        "day_night",
        &serde_json::to_string(&config).map_err(|_| Error::Internal)?,
    )?;
    reset(config);
    Ok(())
}

fn selected(periods: &[Period], minute: u16) -> Option<i64> {
    periods
        .iter()
        .max_by_key(|period| (period.minute <= minute, period.minute))
        .map(|period| period.wallpaper_id)
}

pub fn tick(app: &AppHandle) -> bool {
    let (enabled, next) = SCHEDULE.with_borrow(|(config, prior)| {
        if !config.enabled {
            return (false, None);
        }
        let now = unsafe { GetLocalTime() };
        let next = selected(&config.periods, now.wHour * 60 + now.wMinute);
        (true, (next != *prior).then_some(next).flatten())
    });
    if let Some(id) = next {
        SCHEDULE.with_borrow_mut(|(_, prior)| *prior = Some(id));
        if app.state::<Library>().get(id).is_ok() {
            let _ = apply(app, id, "", "fill", true);
        }
    }
    enabled
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selects_previous_evening_across_midnight() {
        let periods = [
            Period {
                minute: 360,
                wallpaper_id: 1,
            },
            Period {
                minute: 1200,
                wallpaper_id: 2,
            },
        ];
        assert_eq!(selected(&periods, 0), Some(2));
        assert_eq!(selected(&periods, 600), Some(1));
        assert_eq!(selected(&periods, 1250), Some(2));
    }
}
