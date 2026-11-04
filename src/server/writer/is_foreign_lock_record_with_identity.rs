//! Classifying a writer record against a caller-selected index identity.

use super::{IndexIdentity, WriterLockInfo};
use crate::server::lockfile::{is_process_alive, process_start_time};
use std::path::Path;

/// Applies the fork's foreign-record rules, checking reused PIDs before copied indexes.
/// A changed OS start time makes a live PID foreign without needing an index identity.
/// A copied record needs another root, both differing identities, and a readable single-link database.
/// This copied-index rule excludes records at this root, moved indexes, and hard-linked databases.
pub(crate) fn is_foreign_lock_record_with_identity(
    record: &WriterLockInfo,
    project_root: &Path,
    identity: impl FnOnce() -> Option<IndexIdentity>,
) -> bool {
    if record
        .pid_start
        .as_deref()
        .filter(|start| !start.is_empty())
        .is_some_and(|recorded| {
            is_process_alive(record.pid)
                && process_start_time(record.pid).is_some_and(|now| now != recorded)
        })
    {
        return true;
    }
    let here = std::fs::canonicalize(project_root).unwrap_or_else(|_| project_root.to_path_buf());
    let (Some(root), Some(dir_id), Some(db_id)) = (&record.root, &record.dir_id, &record.db_id) else {
        return false;
    };
    if [root, dir_id, db_id].iter().any(|part| part.is_empty()) || Path::new(root) == here {
        return false;
    }
    identity().is_some_and(|current| {
        current.db_links == 1 && *dir_id != current.dir_id && *db_id != current.db_id
    })
}
