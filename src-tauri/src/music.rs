use crate::{
    error::{Error, Result},
    library::Library,
    music_library::{self, Filter, Track, QUEUE_LIMIT},
    music_process::Audio,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

pub const MINI: &str = "music-mini";
const SETTINGS: &str = "music_playback";

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

#[derive(Clone, Copy, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    #[default]
    Stopped,
    Loading,
    Playing,
    Paused,
}

#[derive(Clone, Deserialize, Serialize)]
struct Queue {
    order: Vec<i64>,
    natural: Vec<i64>,
    index: usize,
    volume: u8,
    shuffle: bool,
    repeat: Repeat,
}

impl Default for Queue {
    fn default() -> Self {
        Self {
            order: Vec::new(),
            natural: Vec::new(),
            index: 0,
            volume: 65,
            shuffle: false,
            repeat: Repeat::Off,
        }
    }
}

impl Queue {
    fn current(&self) -> Option<i64> {
        self.order.get(self.index).copied()
    }

    fn reset(&mut self, order: Vec<i64>, id: i64) -> Result<()> {
        let index = order
            .iter()
            .position(|entry| *entry == id)
            .ok_or(Error::NotFound)?;
        self.natural.clone_from(&order);
        self.order = order;
        self.index = index;
        if self.shuffle {
            self.order.remove(index);
            self.order.insert(0, id);
            self.index = 0;
            self.reorder();
        }
        Ok(())
    }

    fn reorder(&mut self) {
        let start = (self.index + 1).min(self.order.len());
        let pending = &mut self.order[start..];
        if self.shuffle {
            shuffle(pending);
        } else {
            let ranks: std::collections::HashMap<_, _> = self
                .natural
                .iter()
                .enumerate()
                .map(|(index, id)| (*id, index))
                .collect();
            pending.sort_by_key(|id| ranks.get(id).copied().unwrap_or(usize::MAX));
        }
    }

    fn next(&mut self, automatic: bool) -> bool {
        if self.order.is_empty() {
            return false;
        }
        if automatic && self.repeat == Repeat::One {
            return true;
        }
        if self.index + 1 < self.order.len() {
            self.index += 1;
            return true;
        }
        if self.repeat != Repeat::All {
            return false;
        }
        let previous = self.current();
        self.index = 0;
        self.order.clone_from(&self.natural);
        if self.shuffle {
            shuffle(&mut self.order);
            if self.order.len() > 1 && self.current() == previous {
                self.order.swap(0, 1);
            }
        }
        true
    }

    fn can_next(&self) -> bool {
        !self.order.is_empty() && (self.index + 1 < self.order.len() || self.repeat == Repeat::All)
    }

    fn insert(&mut self, id: i64, next: bool) -> Result<()> {
        if self.current() == Some(id) {
            return Ok(());
        }
        if self.order.len() >= QUEUE_LIMIT && !self.order.contains(&id) {
            return Err(Error::InvalidInput);
        }
        let current = self.current();
        self.order.retain(|item| *item != id);
        self.natural.retain(|item| *item != id);
        self.index = current
            .and_then(|current| self.order.iter().position(|item| *item == current))
            .unwrap_or(0);
        if next && !self.order.is_empty() {
            self.order.insert(self.index + 1, id);
            let natural_index = current
                .and_then(|current| self.natural.iter().position(|item| *item == current))
                .map_or(0, |position| position + 1);
            self.natural.insert(natural_index, id);
        } else {
            self.order.push(id);
            self.natural.push(id);
        }
        Ok(())
    }

    fn remove(&mut self, id: i64) {
        if let Some(position) = self.order.iter().position(|item| *item == id) {
            self.order.remove(position);
            self.natural.retain(|item| *item != id);
            if position < self.index {
                self.index -= 1;
            }
            self.index = self.index.min(self.order.len().saturating_sub(1));
        }
    }
}

fn shuffle(items: &mut [i64]) {
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    seed |= 1;
    for index in (1..items.len()).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        items.swap(index, seed as usize % (index + 1));
    }
}

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub revision: u64,
    pub status: Status,
    pub track: Option<Track>,
    pub position: f64,
    pub duration: Option<f64>,
    pub volume: u8,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub can_next: bool,
    pub can_previous: bool,
    pub upcoming: Vec<Track>,
    pub remaining: usize,
    pub failure: Option<String>,
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Action {
    PlayFrom { id: i64, filter: Filter },
    Toggle,
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    Seek { seconds: f64 },
    Volume { value: u8 },
    Shuffle { enabled: bool },
    Repeat { mode: Repeat },
    Enqueue { id: i64, next: bool },
    Jump { id: i64 },
    Delete { id: i64 },
    Refresh { id: i64 },
}

type Message = (Action, Option<mpsc::Sender<Result<()>>>);

pub struct Music {
    sender: SyncSender<Message>,
    snapshot: Arc<Mutex<Snapshot>>,
    stopping: Arc<AtomicBool>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl Music {
    pub fn start(app: &AppHandle) -> Result<Self> {
        let (sender, receiver) = mpsc::sync_channel(32);
        let library = app.state::<Library>();
        let mut queue: Queue = library
            .setting(SETTINGS)?
            .and_then(|value| serde_json::from_str(&value).ok())
            .unwrap_or_default();
        queue.order.truncate(QUEUE_LIMIT);
        queue.natural.truncate(QUEUE_LIMIT);
        queue.index = queue.index.min(queue.order.len().saturating_sub(1));
        queue.volume = queue.volume.min(100);
        let track = queue
            .current()
            .and_then(|id| music_library::get(&library, id).ok());
        let session = Session {
            queue,
            track,
            ..Session::default()
        };
        let snapshot = Arc::new(Mutex::new(session.snapshot(&library)));
        let Session { queue, track, .. } = session;
        let stopping = Arc::new(AtomicBool::new(false));
        let handle = app.clone();
        let shared = Arc::clone(&snapshot);
        let shutdown = Arc::clone(&stopping);
        let worker = thread::Builder::new()
            .name("aura-music".into())
            .spawn(move || {
                let mut session = Session {
                    queue,
                    track,
                    ..Session::default()
                };
                session.run(&handle, &shared, &shutdown, receiver);
            })?;
        Ok(Self {
            sender,
            snapshot,
            stopping,
            worker: Mutex::new(Some(worker)),
        })
    }

    pub fn dispatch(&self, action: Action) -> Result<()> {
        self.sender
            .try_send((action, None))
            .map_err(|_| Error::Internal)
    }

    fn request(&self, action: Action) -> Result<()> {
        let (send, reply) = mpsc::channel();
        self.sender
            .try_send((action, Some(send)))
            .map_err(|_| Error::Internal)?;
        reply.recv().map_err(|_| Error::Internal)?
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
        self.snapshot
            .lock()
            .map(|snapshot| snapshot.clone())
            .map_err(|_| Error::Internal)
    }

    pub fn shutdown(&self) {
        self.stopping.store(true, Ordering::Release);
        let _ = self.dispatch(Action::Stop);
        if let Ok(mut worker) = self.worker.lock() {
            if let Some(worker) = worker.take() {
                let _ = worker.join();
            }
        }
    }
}

#[derive(Default)]
struct Session {
    queue: Queue,
    audio: Option<Audio>,
    track: Option<Track>,
    status: Status,
    position: f64,
    loaded_at: Option<Instant>,
    failure: Option<String>,
    failed_in_row: usize,
    revision: u64,
}

impl Session {
    fn run(
        &mut self,
        app: &AppHandle,
        shared: &Mutex<Snapshot>,
        stopping: &AtomicBool,
        receiver: Receiver<Message>,
    ) {
        let library = app.state::<Library>();
        let mut progress = Instant::now();
        while !stopping.load(Ordering::Acquire) {
            let message = if self.audio.is_some() {
                let interval = if self.status == Status::Paused {
                    400
                } else {
                    150
                };
                receiver.recv_timeout(Duration::from_millis(interval))
            } else {
                receiver.recv().map_err(|_| RecvTimeoutError::Disconnected)
            };
            if stopping.load(Ordering::Acquire) {
                break;
            }
            match message {
                Ok((action, response)) => {
                    let persist = !matches!(
                        action,
                        Action::Seek { .. } | Action::Pause | Action::Stop | Action::Refresh { .. }
                    );
                    let mut result = self.apply(&library, action);
                    if result.is_ok() && persist {
                        result = self.persist(&library);
                    }
                    if let Err(error) = &result {
                        self.failure = Some(error.to_string());
                    }
                    self.publish(app, &library, shared);
                    if let Some(response) = response {
                        let _ = response.send(result);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {}
            }
            if self.poll(&library) {
                let _ = self.persist(&library);
                self.publish(app, &library, shared);
            }
            if self.status == Status::Playing && progress.elapsed() >= Duration::from_secs(1) {
                progress = Instant::now();
                if let Ok(mut state) = shared.lock() {
                    state.position = self.position;
                }
                if app.get_webview_window("main").is_some()
                    || app.get_webview_window(MINI).is_some()
                {
                    let _ = app.emit(
                        "music-position",
                        json!({"revision": self.revision, "position": self.position}),
                    );
                }
            }
        }
        self.stop();
    }

    fn persist(&self, library: &Library) -> Result<()> {
        library.put_setting(
            SETTINGS,
            &serde_json::to_string(&self.queue).map_err(|_| Error::Internal)?,
        )
    }

    fn snapshot(&self, library: &Library) -> Snapshot {
        Snapshot {
            revision: self.revision,
            status: self.status,
            track: self.track.clone(),
            position: self.position,
            duration: self.track.as_ref().and_then(|track| track.duration),
            volume: self.queue.volume,
            shuffle: self.queue.shuffle,
            repeat: self.queue.repeat,
            can_next: self.queue.can_next(),
            can_previous: self.queue.index > 0 || self.audio.is_some(),
            upcoming: self
                .queue
                .order
                .iter()
                .skip(self.queue.index + 1)
                .take(30)
                .filter_map(|id| music_library::get(library, *id).ok())
                .collect(),
            remaining: self.queue.order.len().saturating_sub(self.queue.index + 1),
            failure: self.failure.clone(),
        }
    }

    fn publish(&mut self, app: &AppHandle, library: &Library, shared: &Mutex<Snapshot>) {
        self.revision += 1;
        let state = self.snapshot(library);
        if let Ok(mut snapshot) = shared.lock() {
            *snapshot = state.clone();
        }
        let _ = app.emit("music-state", &state);
        let core = app.clone();
        let _ = app.run_on_main_thread(move || crate::music_windows::update(&core, &state));
    }

    fn stop(&mut self) {
        self.audio = None;
        self.status = Status::Stopped;
        self.position = 0.0;
        self.loaded_at = None;
    }

    fn start(&mut self, library: &Library) -> Result<()> {
        self.stop();
        let limit = self.queue.order.len().min(8);
        for attempt in 1..=limit {
            let id = self.queue.current().ok_or(Error::NotFound)?;
            self.track = music_library::get(library, id).ok();
            let result = self
                .track
                .as_ref()
                .ok_or(Error::NotFound)
                .and_then(|track| Audio::start(library.tools(), track, self.queue.volume));
            match result {
                Ok(audio) => {
                    self.audio = Some(audio);
                    self.status = Status::Loading;
                    self.loaded_at = Some(Instant::now());
                    return Ok(());
                }
                Err(error) => {
                    self.failure = Some(self.track.as_ref().map_or_else(
                        || error.to_string(),
                        |track| format!("{} · {error}", track.title),
                    ));
                    if attempt == limit
                        || matches!(error, Error::MissingMediaTool(_) | Error::MediaTool)
                        || !self.queue.next(false)
                    {
                        break;
                    }
                }
            }
        }
        // Leave the failed selection visible so the user can relink it or move to a later track.
        self.track = self
            .queue
            .current()
            .and_then(|id| music_library::get(library, id).ok());
        Ok(())
    }

    fn set_pause(&mut self, library: &Library, pause: bool) -> Result<()> {
        if let Some(audio) = self.audio.as_mut() {
            audio.command(json!(["set_property", "pause", pause]))?;
            self.status = if pause {
                Status::Paused
            } else if self.loaded_at.is_some() {
                Status::Loading
            } else {
                Status::Playing
            };
        } else if !pause {
            self.start(library)?;
        }
        Ok(())
    }

    fn seek(&mut self, seconds: f64) -> Result<()> {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err(Error::InvalidInput);
        }
        if let Some(audio) = self.audio.as_mut() {
            let position = self
                .track
                .as_ref()
                .and_then(|track| track.duration)
                .map_or(seconds, |duration| seconds.min(duration));
            audio.command(json!(["seek", position, "absolute+exact"]))?;
            self.position = position;
        }
        Ok(())
    }

    fn apply(&mut self, library: &Library, action: Action) -> Result<()> {
        self.failure = None;
        match action {
            Action::PlayFrom { id, filter } => {
                self.failed_in_row = 0;
                self.queue
                    .reset(music_library::queue(library, &filter, id)?, id)?;
                self.start(library)?;
            }
            Action::Toggle => {
                self.failed_in_row = 0;
                self.set_pause(
                    library,
                    matches!(self.status, Status::Loading | Status::Playing),
                )?;
            }
            Action::Play => {
                self.failed_in_row = 0;
                self.set_pause(library, false)?;
            }
            Action::Pause => self.set_pause(library, true)?,
            Action::Stop => self.stop(),
            Action::Next => {
                self.failed_in_row = 0;
                if self.queue.next(false) {
                    self.start(library)?;
                }
            }
            Action::Previous => {
                self.failed_in_row = 0;
                if self.position > 3.0 || self.queue.index == 0 {
                    self.seek(0.0)?;
                } else {
                    self.queue.index -= 1;
                    self.start(library)?;
                }
            }
            Action::Seek { seconds } => self.seek(seconds)?,
            Action::Volume { value } => {
                if value > 100 {
                    return Err(Error::InvalidInput);
                }
                if let Some(audio) = self.audio.as_mut() {
                    audio.command(json!(["set_property", "volume", value]))?;
                }
                self.queue.volume = value;
            }
            Action::Shuffle { enabled } => {
                self.queue.shuffle = enabled;
                self.queue.reorder();
            }
            Action::Repeat { mode } => self.queue.repeat = mode,
            Action::Enqueue { id, next } => {
                let track = music_library::get(library, id)?;
                self.queue.insert(id, next)?;
                if self.track.is_none() && self.queue.current() == Some(id) {
                    self.track = Some(track);
                }
            }
            Action::Jump { id } => {
                self.queue.index = self
                    .queue
                    .order
                    .iter()
                    .position(|entry| *entry == id)
                    .ok_or(Error::NotFound)?;
                self.failed_in_row = 0;
                self.start(library)?;
            }
            Action::Delete { id } => {
                music_library::remove_track(library, id)?;
                if self.queue.current() == Some(id) {
                    self.stop();
                }
                self.queue.remove(id);
                self.track = self
                    .queue
                    .current()
                    .and_then(|current| music_library::get(library, current).ok());
            }
            Action::Refresh { id } => {
                if self.queue.current() == Some(id) {
                    self.track = Some(music_library::get(library, id)?);
                }
            }
        }
        Ok(())
    }

    fn poll(&mut self, library: &Library) -> bool {
        let Some(audio) = self.audio.as_mut() else {
            return false;
        };
        let mut changed = false;
        let mut finished = None;
        match audio.events() {
            Ok(events) => {
                for event in events {
                    match event["event"].as_str() {
                        Some("file-loaded") => {
                            if self.status != Status::Paused {
                                self.status = Status::Playing;
                            }
                            self.loaded_at = None;
                            changed = true;
                        }
                        Some("property-change") if event["id"] == 1 => {
                            if let Some(position) = event["data"].as_f64() {
                                self.position = position;
                            }
                        }
                        Some("end-file") => {
                            finished = Some(event["reason"] == "eof");
                            break;
                        }
                        _ => {}
                    }
                }
            }
            Err(_) => finished = Some(false),
        }
        if self
            .loaded_at
            .is_some_and(|start| start.elapsed() > Duration::from_secs(8))
        {
            finished = Some(false);
        }
        if let Some(eof) = finished {
            self.stop();
            if eof {
                self.failed_in_row = 0;
            } else {
                self.failed_in_row += 1;
                self.failure = self
                    .track
                    .as_ref()
                    .map(|track| format!("{} · {}", track.title, Error::MediaTool));
            }
            if self.failed_in_row < self.queue.order.len().min(8) && self.queue.next(eof) {
                let _ = self.start(library);
            }
            return true;
        }
        changed
    }
}

#[tauri::command]
pub fn music_state(app: AppHandle) -> Result<Snapshot> {
    app.state::<Music>().snapshot()
}

#[tauri::command]
pub async fn music_action(app: AppHandle, action: Action) -> Result<()> {
    music_library::blocking(move || app.state::<Music>().request(action)).await
}

#[tauri::command]
pub async fn music_window(app: AppHandle, action: String, pinned: Option<bool>) -> Result<()> {
    match action.as_str() {
        "mini" => show_mini(&app).map_err(|_| Error::Internal),
        "main" => crate::show_view(&app, true).map_err(|_| Error::Internal),
        "pin" => app
            .get_webview_window(MINI)
            .ok_or(Error::NotFound)?
            .set_always_on_top(pinned.unwrap_or(false))
            .map_err(|_| Error::Internal),
        "close" => app
            .get_webview_window(MINI)
            .ok_or(Error::NotFound)?
            .close()
            .map_err(|_| Error::Internal),
        _ => Err(Error::InvalidInput),
    }
}

pub fn show_mini(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MINI) {
        window.show()?;
        window.unminimize()?;
        return window.set_focus();
    }
    WebviewWindowBuilder::new(app, MINI, WebviewUrl::App("index.html?music-mini".into()))
        .title("Aura · Music")
        .inner_size(378.0, 260.0)
        .min_inner_size(340.0, 240.0)
        .resizable(false)
        .maximizable(false)
        .skip_taskbar(true)
        .center()
        .build()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_moves_existing_track_and_retains_selection() -> Result<()> {
        let mut queue = Queue::default();
        queue.reset(vec![1, 2, 3], 2)?;
        queue.insert(1, true)?;
        assert_eq!(queue.order, [2, 1, 3]);
        assert_eq!(queue.current(), Some(2));
        queue.remove(2);
        assert_eq!(queue.current(), Some(1));
        Ok(())
    }

    #[test]
    fn repeats_only_for_matching_transition() -> Result<()> {
        let mut queue = Queue {
            repeat: Repeat::One,
            ..Queue::default()
        };
        queue.reset(vec![1, 2], 1)?;
        assert!(queue.next(true));
        assert_eq!(queue.current(), Some(1));
        assert!(queue.next(false));
        assert!(!queue.next(false));
        queue.repeat = Repeat::All;
        assert!(queue.next(false));
        assert_eq!(queue.current(), Some(1));
        Ok(())
    }

    #[test]
    fn shuffle_starts_at_the_selected_track_and_visits_every_track() -> Result<()> {
        let mut queue = Queue {
            shuffle: true,
            ..Queue::default()
        };
        queue.reset(vec![1, 2, 3, 4], 3)?;
        assert_eq!(queue.current(), Some(3));
        let mut visited = vec![3];
        while queue.next(true) {
            visited.extend(queue.current());
        }
        visited.sort_unstable();
        assert_eq!(visited, [1, 2, 3, 4]);
        Ok(())
    }
}
