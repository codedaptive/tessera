//! Whether a writer record is no holder's.

use super::{read_index_identity, WriterLockInfo};
use crate::server::lockfile::{is_process_alive, process_start_time};
use std::path::Path;

/// Whether `record`, found at `project_root`, must be treated as no holder's though its pid may live, as the
/// fork's `isForeignLockRecord`. Either rule is enough, checked in this order:
///
/// - Reused pid: it records `pid_start`, the pid is alive, and the OS now reports another start time for it.
///   Applies to every record. A record without `pid_start`, or whose holder's start time cannot be read, is
///   not reused by this rule.
/// - Copied index: its `root` is another project's, it carries both identities, this project's index can be
///   read, its database has exactly one hard link, and neither identity is this index's (a copy at another
///   path: cp -R, rsync and clonefile make new inodes). A record at this root is never copied in (a restore
///   in place is followed by its live holder), nor is any at a hard-linked database (shared by definition),
///   nor a project moved within one filesystem (same inodes).
pub fn is_foreign_lock_record(record: &WriterLockInfo, project_root: &Path) -> bool {
    if let Some(recorded) = record.pid_start.as_deref().filter(|s| !s.is_empty()) {
        let now = (record.pid > 0 && is_process_alive(record.pid))
            .then(|| process_start_time(record.pid));
        if let Some(Some(now)) = now {
            if now != recorded {
                return true;
            }
        }
    }
    let here = std::fs::canonicalize(project_root).unwrap_or_else(|_| project_root.to_path_buf());
    let (Some(root), Some(dir_id), Some(db_id)) = (&record.root, &record.dir_id, &record.db_id)
    else {
        return false;
    };
    if root.is_empty() || dir_id.is_empty() || db_id.is_empty() || Path::new(root) == here {
        return false;
    }
    let Some(current) = read_index_identity(project_root) else {
        return false;
    };
    current.db_links == 1 && *dir_id != current.dir_id && *db_id != current.db_id
}
