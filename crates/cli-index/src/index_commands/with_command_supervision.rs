//! Watchdogs scoped to a finite index command, using the server's supervision policy.

use ::cli_support::ServeEnv;
use ::host_lock::lockfile::is_process_alive;
use ::server_host::proxy::current_parent_pid;
use ::server_host::proxy::parse_host_ppid;
use ::server_host::proxy::ppid_poll;
use ::server_host::proxy::supervision_lost_reason;
use ::server_host::supervise::kill_wedged_process;
use ::server_host::supervise::liveness_timeout;
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// Supervises real index progress and database/WAL changes, never an unrelated heartbeat thread.
/// The supplied pulse is called by the owner indexer's progress callback. Enabled parent and liveness
/// checks share a thread that stops and joins on return, error or unwind. Parent loss exits 1, as in the fork.
pub(crate) fn with_command_supervision<T>(
    label: &str, env: &ServeEnv, db: &Path,
    work: impl FnOnce(&mut dyn FnMut()) -> Result<T, String>,
) -> Result<T, String> {
    let timeout = liveness_timeout(env.no_watchdog.as_deref(), env.watchdog_timeout.as_deref());
    let host = parse_host_ppid(env.host_ppid.as_deref());
    let parent_poll = ppid_poll(env.ppid_poll.as_deref())
        .filter(|_| env.parent_pid > 0 && (env.parent_pid != 1 || host.is_some()));
    let last = Arc::new(Mutex::new(Instant::now()));
    let progress = last.clone();
    let (stop, stopped) = mpsc::channel();
    // Match spawn_liveness_watchdog's timeout/5 cadence (50 ms–2 s) to keep checks responsive without busy-polling.
    let live_poll = timeout.map(|t| (t / 5).clamp(Duration::from_millis(50), Duration::from_secs(2)));
    let watcher = if let Some(every) = [live_poll, parent_poll].into_iter().flatten().min() {
        let parent = env.parent_pid;
        let label = label.to_owned();
        let paths = [db.to_path_buf(), std::path::PathBuf::from(format!("{}-wal", db.display()))];
        Some(std::thread::spawn(move || {
            let mut checked_parent = Instant::now();
            let mut previous = stamps(&paths);
            loop {
                match stopped.recv_timeout(every) {
                    Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {},
                }
                if parent_poll.is_some_and(|p| checked_parent.elapsed() >= p) {
                    checked_parent = Instant::now();
                    if let Some(reason) = supervision_lost_reason(parent, current_parent_pid(), host, &is_process_alive) {
                        eprintln!("[CodeGraph {label}] Parent process exited ({reason}); aborting.");
                        std::process::exit(1);
                    }
                }
                if let Some(timeout) = timeout {
                    let current = stamps(&paths);
                    let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
                    if previous != current { *last = Instant::now(); previous = current; }
                    let silent = last.elapsed();
                    if silent > timeout { kill_wedged_process(std::process::id(), silent); break; }
                }
            }
        }))
    } else { None };
    let _watch = ScopedWatch { stop, watcher };
    work(&mut || *progress.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now())
}

fn stamps(paths: &[std::path::PathBuf; 2]) -> [Option<(u64, Option<SystemTime>)>; 2] {
    paths.each_ref().map(|p| std::fs::metadata(p).ok().map(|m| (m.len(), m.modified().ok())))
}

struct ScopedWatch { stop: mpsc::Sender<()>, watcher: Option<std::thread::JoinHandle<()>> }
impl Drop for ScopedWatch {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(watcher) = self.watcher.take() { let _ = watcher.join(); }
    }
}
