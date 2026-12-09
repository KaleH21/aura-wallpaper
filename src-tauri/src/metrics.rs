use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    time::Instant,
};
use windows::Win32::{
    Foundation::{CloseHandle, FILETIME, HANDLE},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        },
        ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
    },
};

struct OwnedHandle(HANDLE);
impl Drop for OwnedHandle {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

struct Reading {
    ram: Option<usize>,
    ticks: u64,
    identity: u64,
}

type Sample = (Instant, HashMap<u32, (u64, u64)>);
thread_local! { static LAST: RefCell<Option<Sample>> = const { RefCell::new(None) }; }

fn filetime(value: FILETIME) -> u64 {
    (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime)
}

fn read(pid: u32) -> Option<Reading> {
    // Query only per-process resource data using a limited-information handle.
    unsafe {
        let process = OwnedHandle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?);
        let mut counts = PROCESS_MEMORY_COUNTERS::default();
        let bytes = std::mem::size_of_val(&counts) as u32;
        counts.cb = bytes;
        let ram = GetProcessMemoryInfo(process.0, &mut counts, bytes)
            .is_ok()
            .then_some(counts.WorkingSetSize);
        let [mut born, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
        GetProcessTimes(process.0, &mut born, &mut exited, &mut kernel, &mut user).ok()?;
        Some(Reading {
            ram,
            ticks: filetime(kernel) + filetime(user),
            identity: filetime(born),
        })
    }
}

fn descendants(pid: u32) -> Option<Vec<(u32, bool)>> {
    // The snapshot has one owned handle and is read only when the dashboard samples.
    unsafe {
        let snapshot = OwnedHandle(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?);
        let mut value = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        Process32FirstW(snapshot.0, &mut value).ok()?;
        let mut rows = Vec::new();
        loop {
            let len = value
                .szExeFile
                .iter()
                .position(|c| *c == 0)
                .unwrap_or(value.szExeFile.len());
            let webview = String::from_utf16_lossy(&value.szExeFile[..len])
                .eq_ignore_ascii_case("msedgewebview2.exe");
            rows.push((value.th32ProcessID, value.th32ParentProcessID, webview));
            if Process32NextW(snapshot.0, &mut value).is_err() {
                break;
            }
        }
        let mut tree = HashSet::from([pid]);
        loop {
            let before = tree.len();
            for (child, parent, _) in &rows {
                if tree.contains(parent) {
                    tree.insert(*child);
                }
            }
            if tree.len() == before {
                break;
            }
        }
        Some(
            rows.into_iter()
                .filter_map(|(child, _, webview)| tree.contains(&child).then_some((child, webview)))
                .collect(),
        )
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metrics {
    pub core_ram: Option<usize>,
    pub player_ram: Option<usize>,
    pub webview_ram: Option<usize>,
    pub total_ram: Option<usize>,
    pub core_cpu: Option<f64>,
    pub player_cpu: Option<f64>,
}

pub fn sample(players: &[u32]) -> Metrics {
    let now = Instant::now();
    let core = std::process::id();
    let tree = descendants(core);
    let mut ids = HashSet::from([core]);
    ids.extend(players.iter().copied());
    if let Some(tree) = &tree {
        ids.extend(tree.iter().map(|(id, _)| *id));
    }
    let readings: HashMap<_, _> = ids
        .into_iter()
        .filter_map(|id| Some((id, read(id)?)))
        .collect();
    let ram = |id: u32| readings.get(&id)?.ram;
    LAST.with_borrow_mut(|last| {
        let cpu = |pid: u32| {
            let (time, previously) = last.as_ref()?;
            let (identity, ticks) = previously.get(&pid)?;
            let current = readings.get(&pid)?;
            if *identity != current.identity {
                return None;
            }
            let elapsed = now.duration_since(*time).as_secs_f64();
            if !(0.2..=10.0).contains(&elapsed) {
                return None;
            }
            let logical = std::thread::available_parallelism().ok()?.get() as f64;
            Some(
                (current.ticks.saturating_sub(*ticks) as f64 / (100_000.0 * elapsed * logical))
                    .min(100.0),
            )
        };
        let value = Metrics {
            core_ram: ram(core),
            player_ram: players
                .iter()
                .copied()
                .map(ram)
                .try_fold(0, |total, amount| amount.map(|amount| total + amount)),
            webview_ram: tree.as_ref().and_then(|items| {
                items
                    .iter()
                    .filter(|(_, webview)| *webview)
                    .map(|(id, _)| ram(*id))
                    .try_fold(0, |total, amount| amount.map(|amount| total + amount))
            }),
            total_ram: tree.as_ref().and_then(|items| {
                items
                    .iter()
                    .map(|(id, _)| ram(*id))
                    .try_fold(0, |total, amount| amount.map(|amount| total + amount))
            }),
            core_cpu: cpu(core),
            player_cpu: players
                .iter()
                .copied()
                .map(cpu)
                .try_fold(0.0, |total, amount| amount.map(|amount| total + amount)),
        };
        *last = Some((
            now,
            readings
                .iter()
                .map(|(id, read)| (*id, (read.identity, read.ticks)))
                .collect(),
        ));
        value
    })
}
