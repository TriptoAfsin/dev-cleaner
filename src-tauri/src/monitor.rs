//! Live CPU, memory and disk figures, the process list with a verdict on each
//! app, ending processes, and freeing memory.

use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use sysinfo::{Disks, Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// How long a free-space reading of the system disk is reused.
const DISK_TTL: Duration = Duration::from_secs(10);
/// Callers this close together share one process snapshot: a refresh walks
/// every process, and CPU figures need some time between reads anyway.
const PROCS_TTL: Duration = Duration::from_millis(1000);
/// The compressed-store reader starts PowerShell (close to a second of CPU),
/// so it runs often only while someone is looking at live figures.
const COMPRESSED_WATCHED: u64 = 30;
const COMPRESSED_IDLE: u64 = 300;
/// Live figures polled within this many seconds count as being watched.
const WATCHED_FOR: u64 = 20;

pub struct Monitor {
    pub sys: Mutex<System>,
    /// Compressed-store size, read off-thread: it needs PowerShell, which is
    /// too slow for every live tick. 0 means unknown.
    pub compressed: Arc<AtomicU64>,
    /// Unix seconds of the last live-stats request.
    last_live: Arc<AtomicU64>,
    disk: Mutex<Option<(Instant, Option<DiskStat>)>>,
    procs: Mutex<Option<(Instant, Vec<ProcGroup>)>>,
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl Monitor {
    pub fn new() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, kind());
        let compressed = Arc::new(AtomicU64::new(0));
        let last_live = Arc::new(AtomicU64::new(unix_now()));
        // macOS reads it on every live tick too; this keeps it fresh for the
        // pressure history while nobody is looking.
        if cfg!(any(windows, target_os = "macos")) {
            let c = Arc::clone(&compressed);
            let seen = Arc::clone(&last_live);
            std::thread::spawn(move || {
                let mut last_read: Option<u64> = None;
                loop {
                    let now = unix_now();
                    let watched = now.saturating_sub(seen.load(Ordering::Relaxed)) < WATCHED_FOR;
                    let every = if watched { COMPRESSED_WATCHED } else { COMPRESSED_IDLE };
                    if last_read.is_none_or(|t| now.saturating_sub(t) >= every) {
                        if let Some(n) = crate::sysinfo_dev::compressed_now() {
                            c.store(n, Ordering::Relaxed);
                        }
                        last_read = Some(unix_now());
                    }
                    std::thread::sleep(Duration::from_secs(5));
                }
            });
        }
        Self { sys: Mutex::new(sys), compressed, last_live, disk: Mutex::new(None), procs: Mutex::new(None) }
    }

    /// Fresh per-process memory, for callers that look up single PIDs
    /// (services). The live tick no longer refreshes it.
    pub fn refresh_process_memory(&self) {
        if let Ok(mut sys) = self.sys.lock() {
            sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_memory());
        }
    }

    /// The system disk, re-read at most every DISK_TTL.
    fn cached_disk(&self) -> Option<DiskStat> {
        let mut slot = self.disk.lock().unwrap();
        if let Some((at, d)) = slot.as_ref() {
            if at.elapsed() < DISK_TTL {
                return d.clone();
            }
        }
        let d = system_disk();
        *slot = Some((Instant::now(), d.clone()));
        d
    }
}

fn kind() -> ProcessRefreshKind {
    ProcessRefreshKind::nothing().with_cpu().with_memory().with_exe(sysinfo::UpdateKind::OnlyIfNotSet)
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DiskStat {
    pub mount: String,
    pub total: u64,
    pub free: u64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LiveStats {
    pub cpu: f32,
    pub cores: Vec<f32>,
    pub mem_total: u64,
    pub mem_used: u64,
    pub mem_available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    /// Bytes held by the OS memory compressor, when it can be read.
    pub compressed: Option<u64>,
    pub disk: Option<DiskStat>,
    pub process_count: usize,
    pub uptime: u64,
}

pub fn live(m: &Monitor) -> LiveStats {
    m.last_live.store(unix_now(), Ordering::Relaxed);
    let disk = m.cached_disk();
    let mut sys = m.sys.lock().unwrap();
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    // Only the count is needed here. Refreshing nothing per process skips the
    // per-process handle work and leaves the CPU baseline for the process list.
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut mem_available = sys.available_memory();
    // macOS: sysinfo's "available" drops to 0 under compression; read the
    // kernel counters ourselves (cheap), and keep the compressed size fresh.
    #[cfg(target_os = "macos")]
    if let Some(v) = crate::sysinfo_dev::mac_vm() {
        mem_available = v.available;
        m.compressed.store(v.compressed, Ordering::Relaxed);
    }
    let compressed = Some(m.compressed.load(Ordering::Relaxed)).filter(|n| *n > 0);
    LiveStats {
        cpu: sys.global_cpu_usage(),
        cores: sys.cpus().iter().map(|c| c.cpu_usage()).collect(),
        mem_total: sys.total_memory(),
        mem_used: sys.used_memory(),
        mem_available,
        swap_total: sys.total_swap(),
        swap_used: sys.used_swap(),
        compressed,
        disk,
        process_count: sys.processes().len(),
        uptime: System::uptime(),
    }
}

pub fn system_disk() -> Option<DiskStat> {
    let disks = Disks::new_with_refreshed_list();
    let want = if cfg!(windows) {
        std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()) + "\\"
    } else {
        "/".into()
    };
    let pick = disks
        .list()
        .iter()
        .find(|d| d.mount_point().to_string_lossy().eq_ignore_ascii_case(&want))
        // macOS: the data volume holds user files.
        .or_else(|| disks.list().iter().find(|d| d.mount_point().to_string_lossy() == "/System/Volumes/Data"))
        .or_else(|| disks.list().first())?;
    Some(DiskStat {
        mount: pick.mount_point().to_string_lossy().trim_end_matches('\\').to_string(),
        total: pick.total_space(),
        free: pick.available_space(),
    })
}

// ---------------------------------------------------------------- processes

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Safe,
    SaveFirst,
    System,
    Unknown,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProcGroup {
    pub name: String,
    pub pids: Vec<u32>,
    pub memory: u64,
    /// Share of the whole machine, 0-100.
    pub cpu: f32,
    pub verdict: Verdict,
    pub reason: String,
    pub protected: bool,
    pub exe: Option<String>,
}

fn display_name(raw: &str) -> String {
    let n = raw.strip_suffix(".exe").or_else(|| raw.strip_suffix(".EXE")).unwrap_or(raw);
    n.to_string()
}

/// Inside a Flatpak, sysinfo sees only the sandbox; list the host's
/// processes with `ps` instead. CPU here is ps's lifetime average.
fn host_processes() -> Vec<ProcGroup> {
    let Some(out) = crate::util::run_capture(Path::new("ps"), &["-eo", "pid=,rss=,pcpu=,comm="], std::time::Duration::from_secs(8)) else {
        return vec![];
    };
    let ncpu = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f32;
    let mut groups: HashMap<String, ProcGroup> = HashMap::new();
    for line in out.lines() {
        let mut it = line.split_whitespace();
        let (Some(pid), Some(rss), Some(cpu)) = (it.next(), it.next(), it.next()) else { continue };
        let name: String = it.collect::<Vec<_>>().join(" ");
        let (Ok(pid), Ok(rss), Ok(cpu)) = (pid.parse::<u32>(), rss.parse::<u64>(), cpu.parse::<f32>()) else { continue };
        if name.is_empty() {
            continue;
        }
        let g = groups.entry(name.to_ascii_lowercase()).or_insert_with(|| {
            let (verdict, reason) = classify(&name, pid);
            ProcGroup { protected: verdict == Verdict::System, name: name.clone(), pids: vec![], memory: 0, cpu: 0.0, verdict, reason: reason.into(), exe: None }
        });
        g.pids.push(pid);
        g.memory += rss * 1024;
        g.cpu += cpu / ncpu;
    }
    let mut out: Vec<ProcGroup> = groups.into_values().collect();
    out.sort_by_key(|g| std::cmp::Reverse(g.memory));
    out
}

pub fn processes(m: &Monitor) -> Vec<ProcGroup> {
    let mut cache = m.procs.lock().unwrap();
    if let Some((at, list)) = cache.as_ref() {
        if at.elapsed() < PROCS_TTL {
            return list.clone();
        }
    }
    let list = if crate::util::in_flatpak() { host_processes() } else { read_processes(m) };
    *cache = Some((Instant::now(), list.clone()));
    list
}

fn read_processes(m: &Monitor) -> Vec<ProcGroup> {
    let mut sys = m.sys.lock().unwrap();
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, kind());
    let ncpu = sys.cpus().len().max(1) as f32;
    let me = std::process::id();
    let mut groups: HashMap<String, ProcGroup> = HashMap::new();
    for (pid, p) in sys.processes() {
        let raw = p.name().to_string_lossy().to_string();
        if raw.is_empty() {
            continue;
        }
        let name = display_name(&raw);
        let g = groups.entry(name.to_ascii_lowercase()).or_insert_with(|| {
            let (verdict, reason) = classify(&name, pid.as_u32());
            ProcGroup {
                protected: verdict == Verdict::System,
                name: name.clone(),
                pids: vec![],
                memory: 0,
                cpu: 0.0,
                verdict,
                reason: reason.into(),
                exe: p.exe().map(|e| e.to_string_lossy().to_string()),
            }
        });
        g.pids.push(pid.as_u32());
        g.memory += p.memory();
        g.cpu += p.cpu_usage() / ncpu;
        if pid.as_u32() == me {
            g.verdict = Verdict::System;
            g.protected = true;
            g.reason = "This app".into();
        }
    }
    let mut out: Vec<ProcGroup> = groups.into_values().collect();
    out.sort_by_key(|g| std::cmp::Reverse(g.memory));
    out
}

/// A verdict and a short reason for an app, by name (definitions/processes.json).
/// Conservative: anything the OS needs is protected, anything that may hold
/// unsaved work says so.
pub fn classify(name: &str, pid: u32) -> (Verdict, &'static str) {
    let n = name.to_ascii_lowercase();
    let n = n.as_str();
    if pid <= 4 {
        return (Verdict::System, "Core of the OS");
    }
    let p = &crate::defs::get().processes;
    for (map, v) in [(&p.system, Verdict::System), (&p.save_first, Verdict::SaveFirst), (&p.safe, Verdict::Safe)] {
        if let Some(why) = map.get(n) {
            return (v, why.as_str());
        }
    }
    let h = &p.helpers;
    if h.suffixes.iter().any(|x| n.ends_with(x.as_str())) || h.contains.iter().any(|x| n.contains(x.as_str())) {
        return (Verdict::Safe, h.reason.as_str());
    }
    (Verdict::Unknown, "Not recognised, check before ending")
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KillResult {
    pub ended: u32,
    pub failed: u32,
    pub freed: u64,
}

/// End the given processes, refusing anything protected.
/// Inside a Flatpak, end host processes with the host's `kill`.
fn host_kill(pids: &[u32]) -> KillResult {
    let groups = host_processes();
    let mut res = KillResult { ended: 0, failed: 0, freed: 0 };
    for &pid in pids {
        let Some(g) = groups.iter().find(|g| g.pids.contains(&pid)) else { continue };
        if g.protected {
            res.failed += 1;
            continue;
        }
        let ok = crate::util::run_ok(Path::new("kill"), &["-TERM", &pid.to_string()], std::time::Duration::from_secs(5));
        if ok {
            res.ended += 1;
            res.freed += g.memory / g.pids.len().max(1) as u64;
        } else {
            res.failed += 1;
        }
    }
    res
}

pub fn kill(m: &Monitor, pids: &[u32]) -> KillResult {
    let res = kill_now(m, pids);
    // The next list must show what was ended, not a snapshot from before.
    *m.procs.lock().unwrap() = None;
    res
}

fn kill_now(m: &Monitor, pids: &[u32]) -> KillResult {
    if crate::util::in_flatpak() {
        return host_kill(pids);
    }
    let mut sys = m.sys.lock().unwrap();
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, kind());
    let me = std::process::id();
    let mut res = KillResult { ended: 0, failed: 0, freed: 0 };
    for &pid in pids {
        let Some(p) = sys.process(Pid::from_u32(pid)) else { continue };
        let name = display_name(&p.name().to_string_lossy());
        if pid == me || classify(&name, pid).0 == Verdict::System {
            res.failed += 1;
            continue;
        }
        let mem = p.memory();
        if p.kill() {
            res.ended += 1;
            res.freed += mem;
        } else {
            res.failed += 1;
        }
    }
    res
}

// ------------------------------------------------------------- free memory

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeResult {
    pub before: u64,
    pub after: u64,
    pub trimmed: u32,
    pub note: String,
}

pub fn free_memory(m: &Monitor) -> FreeResult {
    let before = {
        let mut sys = m.sys.lock().unwrap();
        sys.refresh_memory();
        sys.used_memory()
    };
    let (trimmed, note) = trim();
    std::thread::sleep(Duration::from_millis(600));
    let after = {
        let mut sys = m.sys.lock().unwrap();
        sys.refresh_memory();
        sys.used_memory()
    };
    FreeResult { before, after, trimmed, note }
}

/// Windows: ask every process we may open to give back idle pages. Nothing is
/// closed; pages come back from the standby list as soon as they are touched.
#[cfg(windows)]
fn trim() -> (u32, String) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA};
    let mut sys = System::new();
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let mut n = 0;
    for pid in sys.processes().keys() {
        // SAFETY: plain Win32 calls on handles we open and close here.
        unsafe {
            let h = OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid.as_u32());
            if h.is_null() {
                continue;
            }
            if K32EmptyWorkingSet(h) != 0 {
                n += 1;
            }
            CloseHandle(h);
        }
    }
    let note = if crate::sysinfo_dev::is_admin() {
        "Trimmed idle memory from every app."
    } else {
        "Trimmed idle memory from your apps. Run as admin to include services."
    };
    (n, note.into())
}

/// macOS: `purge` flushes the disk cache. It needs an admin password.
#[cfg(target_os = "macos")]
fn trim() -> (u32, String) {
    let ok = crate::util::run_ok(
        std::path::Path::new("/usr/bin/osascript"),
        &["-e", "do shell script \"/usr/sbin/purge\" with administrator privileges"],
        std::time::Duration::from_secs(60),
    );
    if ok {
        (1, "Flushed inactive memory with purge.".into())
    } else {
        (0, "purge was cancelled or is unavailable.".into())
    }
}

/// Linux: drop the page cache. Needs root, asked for through pkexec.
#[cfg(target_os = "linux")]
fn trim() -> (u32, String) {
    let ok = crate::util::which("pkexec").is_some_and(|pk| {
        crate::util::run_ok(&pk, &["sh", "-c", "sync; echo 1 > /proc/sys/vm/drop_caches"], std::time::Duration::from_secs(60))
    });
    if ok {
        (1, "Dropped the page cache.".into())
    } else {
        (0, "Cancelled, or pkexec is not available.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_processes_are_protected() {
        assert_eq!(classify("csrss", 600).0, Verdict::System);
        assert_eq!(classify("System", 4).0, Verdict::System);
        assert_eq!(classify("WindowServer", 300).0, Verdict::System);
    }

    #[test]
    fn editors_ask_to_save_first_and_browsers_are_safe() {
        assert_eq!(classify("Code", 9000).0, Verdict::SaveFirst);
        assert_eq!(classify("chrome", 9000).0, Verdict::Safe);
        assert_eq!(classify("some-random-tool", 9000).0, Verdict::Unknown);
    }
}
