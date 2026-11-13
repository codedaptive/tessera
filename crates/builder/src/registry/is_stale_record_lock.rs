//! Judging a held record lock (fork 4fdda779 project-registry.ts:137-144, :179-200).

use std::time::Duration;

/// Age past which a lock with no parseable pid may be taken over. On filesystems without hard links the lock is
/// empty between its exclusive create and its write; 10 s allows for that write before calling it abandoned.
const STALE_WITHOUT_PID: Duration = Duration::from_secs(10);

/// Whether a record lock reading `raw`, last written `age` ago, may be taken over. A parseable pid on the first
/// line (digits only, above 0, a u32) is judged without the age: `own_pid` or a pid `alive` says is gone is stale,
/// another live pid never is. `with_record_lock` lets one caller per process hold or take a record lock at a time,
/// so a lock naming this process's own pid, seen by that caller, is a leftover from a failed release. Without a parseable pid, the lock is stale once older than 10 s.
pub fn is_stale_record_lock(raw: &str, age: Duration, own_pid: u32, alive: &dyn Fn(u32) -> bool) -> bool {
    let first = raw.split('\n').next().unwrap_or_default();
    let pid = first
        .bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| first.parse::<u32>().ok())
        .flatten()
        .filter(|&p| p > 0);
    match pid {
        Some(pid) => pid == own_pid || !alive(pid),
        None => age > STALE_WITHOUT_PID,
    }
}
