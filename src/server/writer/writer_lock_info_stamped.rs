//! `WriterLockInfo::stamped`.

use super::{read_index_identity, WriterLockInfo};
use crate::server::lockfile::process_start_time;
use std::path::Path;

impl WriterLockInfo {
    /// The record this process writes on `project_root` for `mode` at `started_at` (ms), as the fork's
    /// `lockStamp`: not ready yet, with the canonical root, the index identity when it can be read, and this
    /// process's start time when it can be read.
    pub fn stamped(project_root: &Path, mode: &str, started_at: u64) -> WriterLockInfo {
        let root =
            std::fs::canonicalize(project_root).unwrap_or_else(|_| project_root.to_path_buf());
        let identity = read_index_identity(project_root);
        WriterLockInfo {
            pid: std::process::id(),
            mode: mode.to_string(),
            started_at,
            ready: Some(false),
            root: Some(root.to_string_lossy().into_owned()),
            dir_id: identity.as_ref().map(|i| i.dir_id.clone()),
            db_id: identity.map(|i| i.db_id),
            pid_start: process_start_time(std::process::id()),
        }
    }
}
