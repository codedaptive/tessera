//! The lock every change to one record runs under (fork 4fdda779 project-registry.ts:133-254).

use super::{is_stale_record_lock, next_pause, now_iso::now_iso, record_path, registry_dir};
use host_lock::lockfile::{create_lock_file, is_process_alive, remove_lock_if_unchanged, snapshot_lock};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

/// The first pause on a held lock; `next_pause` doubles it from here.
const FIRST_PAUSE: Duration = Duration::from_millis(1);

/// One caller per process between taking a record lock and releasing it. The fork runs registry calls on one
/// thread (project-registry.ts:191-194); the builder serves each request on its own thread, and two threads of one
/// process would each read the other's live lock as this pid's leftover and both enter. Held, a lock file naming
/// this pid can only be a leftover, which is what `is_stale_record_lock` assumes.
static IN_PROCESS: Mutex<()> = Mutex::new(());

/// Runs `f` holding `canonical_root`'s record lock, `<record>.json.lock`, so two processes changing one root never
/// lose each other's bit or nonce. The lock is created in one step already complete (`create_lock_file`), its body
/// `<pid>\n<ISO 8601 time of the create>`. A lock judged stale (`is_stale_record_lock`, from one snapshot and the
/// file's mtime age) is removed only while it is still that very file (`remove_lock_if_unchanged`), and a lock
/// gone by the time it is looked at is tried again at once. Otherwise the thread sleeps with growing pauses until
/// `wait` has passed since the first attempt, then fails naming the lock. The lock is removed afterwards only if it
/// still holds this call's body. The whole call runs under a process-wide guard (`IN_PROCESS`), so callers in one
/// process take turns; the time spent waiting for the guard is not counted against `wait`. If `f` panics the lock
/// file stays, holding this pid: the next call in this process judges it stale and takes it over, while another
/// process sees a live pid, waits out `wait`, then fails. The guard itself is recovered from the panic.
pub fn with_record_lock<T>(
    state_dir: &Path,
    canonical_root: &str,
    wait: Duration,
    f: impl FnOnce() -> io::Result<T>,
) -> io::Result<T> {
    let _turn = IN_PROCESS.lock().unwrap_or_else(PoisonError::into_inner);
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(registry_dir(state_dir))?;
    let mut name = record_path(state_dir, canonical_root).into_os_string();
    name.push(".lock");
    let lock = PathBuf::from(name);
    let deadline = Instant::now() + wait;
    let mut pause = FIRST_PAUSE;
    let body = loop {
        let body = format!("{}\n{}", std::process::id(), now_iso());
        if create_lock_file(&lock, &body)? {
            break body;
        }
        clear_if_stale(&lock);
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::Error::other(format!(
                "The project registry record of {canonical_root} is locked by another process ({})",
                lock.display()
            )));
        }
        if !lock.exists() {
            continue;
        }
        std::thread::sleep(pause.min(left));
        pause = next_pause(pause);
    };
    let result = f();
    if snapshot_lock(&lock).ok().flatten().is_some_and(|now| now.raw == body) {
        let _ = std::fs::remove_file(&lock);
    }
    result
}

/// Removes `lock` when it is stale. An unreadable lock counts as held, and one whose mtime cannot be read is not
/// judged (the next create attempt decides). The fork reads the mtime only for a lock with no parseable pid.
fn clear_if_stale(lock: &Path) {
    let Ok(Some(snap)) = snapshot_lock(lock) else {
        return;
    };
    let Ok(modified) = std::fs::metadata(lock).and_then(|m| m.modified()) else {
        return;
    };
    let age = SystemTime::now().duration_since(modified).unwrap_or_default();
    if is_stale_record_lock(&snap.raw, age, std::process::id(), &is_process_alive) {
        remove_lock_if_unchanged(lock, &snap);
    }
}
