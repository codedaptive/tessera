//! Taking a project's writer lock.

use super::{decode_writer_lock, writer_pid_path, WriterAcquire, WriterLockInfo};
use crate::server::lockfile::{
    create_lock_file, is_process_alive, remove_lock_if_unchanged, snapshot_lock,
};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Takes `lock_file` (`writer.pid` or `rebuild.pid`) of `project_root` for `mode`, as the fork's
/// `tryAcquireWriterLock`: the stamped record is created in one step (`create_lock_file`). A lock already held
/// by this process is its own. One held by a dead pid, a malformed record or a foreign one
/// (`is_foreign_lock_record`) is stale: judged from one snapshot, removed only while it is still that file
/// (under the takeover guard), and the create tried once more, which stays exclusive. A live holder whose
/// record is not foreign keeps it (`Taken`). An unreadable lock is left in place and reported taken. `Err`
/// when the index folder cannot be created or the lock cannot be written at all.
pub fn try_acquire_writer_lock(
    project_root: &Path,
    mode: &str,
    lock_file: &str,
) -> std::io::Result<WriterAcquire> {
    let pid_path = writer_pid_path(project_root, lock_file);
    if let Some(dir) = pid_path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    let info = WriterLockInfo::stamped(project_root, mode, now);
    let body = serde_json::to_string(&info).unwrap_or_default() + "\n";
    let attempt = || -> std::io::Result<(WriterAcquire, Option<_>)> {
        if create_lock_file(&pid_path, &body)? {
            let acquired = WriterAcquire::Acquired {
                pid_path: pid_path.clone(),
                info: info.clone(),
            };
            return Ok((acquired, None));
        }
        let snapshot = snapshot_lock(&pid_path).ok().flatten();
        let existing = snapshot
            .as_ref()
            .and_then(|s| decode_writer_lock(&s.raw, Some(project_root)));
        Ok((
            WriterAcquire::Taken {
                existing,
                pid_path: pid_path.clone(),
            },
            snapshot,
        ))
    };
    let (first, snapshot) = attempt()?;
    let WriterAcquire::Taken { existing, .. } = &first else {
        return Ok(first);
    };
    match existing {
        Some(holder) if holder.pid == std::process::id() => Ok(WriterAcquire::Acquired {
            pid_path: pid_path.clone(),
            info: holder.clone(),
        }),
        Some(holder) if holder.pid > 0 && is_process_alive(holder.pid) => Ok(first),
        _ => {
            let Some(snapshot) = snapshot else {
                return Ok(first);
            };
            remove_lock_if_unchanged(&pid_path, &snapshot);
            Ok(attempt()?.0)
        }
    }
}
