use crate::{apply, error::Result, library::Library, playlist};
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager};

thread_local! {
    static CURRENT: RefCell<Option<Scheduled>> = const { RefCell::new(None) };
}

struct Scheduled {
    id: i64,
    current: Option<i64>,
    every: Duration,
    due: Instant,
}

pub fn refresh(library: &Library) -> Result<()> {
    let enabled = playlist::list(library)?
        .into_iter()
        .find(|item| item.enabled && !item.items.is_empty());
    CURRENT.with_borrow_mut(|scheduled| {
        *scheduled = enabled.map(|playlist| {
            let every = Duration::from_secs(u64::from(playlist.interval_seconds));
            Scheduled {
                id: playlist.id,
                current: None,
                every,
                due: Instant::now() + every,
            }
        });
    });
    Ok(())
}

pub fn advance(app: &AppHandle, force: bool) -> Result<()> {
    CURRENT.with_borrow_mut(|entry| {
        let Some(schedule) = entry.as_mut() else {
            return Ok(());
        };
        if !force && schedule.due > Instant::now() {
            return Ok(());
        }
        schedule.due = Instant::now() + schedule.every;
        let library = app.state::<Library>();
        if let Some(id) = playlist::next(&library, schedule.id, schedule.current)? {
            apply(app, id, "", "fill", true)?;
            schedule.current = Some(id);
        } else {
            *entry = None;
        }
        Ok(())
    })
}

pub fn applied(playlist_id: i64, wallpaper_id: i64) {
    CURRENT.with_borrow_mut(|entry| {
        if let Some(schedule) = entry.as_mut().filter(|schedule| schedule.id == playlist_id) {
            schedule.current = Some(wallpaper_id);
            schedule.due = Instant::now() + schedule.every;
        }
    });
}
