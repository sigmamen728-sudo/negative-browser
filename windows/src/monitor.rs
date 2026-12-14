use std::{
    collections::HashMap,
    sync::mpsc::{self, SyncSender},
    time::Instant,
};
use windows::Win32::{
    Foundation::{CloseHandle, FILETIME},
    System::{
        ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX2},
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::{GetActiveProcessorCount, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
    },
};

#[derive(Clone, Copy, Default)]
pub struct Sample {
    pub working_set: u64,
    pub cpu_percent: Option<f64>,
    pub pressure: bool,
    pub process_count: usize,
    pub private_only: bool,
}

#[derive(Clone, Copy)]
struct Reading {
    born: u64,
    cpu: u64,
    working_set: u64,
    private: bool,
}

pub fn spawn(report: impl Fn(Sample) + Send + 'static) -> SyncSender<Vec<u32>> {
    let (send, recv) = mpsc::sync_channel::<Vec<u32>>(1);
    std::thread::spawn(move || {
        let mut previous = HashMap::<u32, Reading>::new();
        let mut current = HashMap::<u32, Reading>::new();
        let mut previous_at = None::<Instant>;
        let cores = unsafe { GetActiveProcessorCount(0xffff) }.max(1);
        while let Ok(mut ids) = recv.recv() {
            ids.push(std::process::id());
            ids.sort_unstable();
            ids.dedup();
            current.clear();
            current.extend(ids.into_iter().filter_map(|pid|read(pid).map(|reading|(pid,reading))));
            let now = Instant::now();
            let delta: u64 = current.iter().map(|(pid, reading)| {
                previous.get(pid).filter(|old| old.born == reading.born)
                    .map_or(0, |old| reading.cpu.saturating_sub(old.cpu))
            }).sum();
            let cpu_percent = previous_at.map(|last| {
                100.0 * delta as f64 / 10_000_000.0 / (now - last).as_secs_f64() / f64::from(cores)
            });
            let working_set = current.values().map(|reading| reading.working_set).sum();
            let mut system = MEMORYSTATUSEX {
                dwLength: size_of::<MEMORYSTATUSEX>() as u32,
                ..Default::default()
            };
            let pressure = unsafe { GlobalMemoryStatusEx(&mut system) }.is_ok()
                && system.dwMemoryLoad >= 85;
            let private_only=current.values().all(|reading|reading.private);
            report(Sample { working_set, cpu_percent, pressure, process_count:current.len(), private_only });
            std::mem::swap(&mut previous,&mut current);
            previous_at = Some(now);
        }
    });
    send
}

pub fn rss(pid:u32)->Option<u64>{read(pid).map(|r|r.working_set)}
fn read(pid: u32) -> Option<Reading> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let [mut born, mut exit, mut kernel, mut user] = <[FILETIME; 4]>::default();
        let timing = GetProcessTimes(process, &mut born, &mut exit, &mut kernel, &mut user);
        let mut extended=PROCESS_MEMORY_COUNTERS_EX2 {
            cb:size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
            ..Default::default()
        };
        let private=K32GetProcessMemoryInfo(
            process,(&mut extended as *mut PROCESS_MEMORY_COUNTERS_EX2).cast(),extended.cb
        ).as_bool();
        let usage=if private {
            Some(extended.PrivateWorkingSetSize as u64)
        } else {
            let mut normal=PROCESS_MEMORY_COUNTERS {
                cb:size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                ..Default::default()
            };
            let size=normal.cb;
            K32GetProcessMemoryInfo(process,&mut normal,size).as_bool().then_some(normal.WorkingSetSize as u64)
        };
        let _ = CloseHandle(process);
        timing.ok()?;
        Some(Reading {
            born:ticks(born),
            cpu:ticks(kernel)+ticks(user),
            working_set:usage?,
            private,
        })
    }
}

fn ticks(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}
