//! Writer-lock records and identities for the `_at_path` tests.

use super::{IndexIdentity, WriterLockInfo};
use std::path::Path;

/// An unstamped record held by `pid`.
pub(super) fn record(pid: u32) -> WriterLockInfo {
    WriterLockInfo {
        pid,
        mode: "builder".into(),
        started_at: 1,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: None,
    }
}

/// Writes `info` as JSON at `pid_path`, creating its folder.
pub(super) fn put(pid_path: &Path, info: &WriterLockInfo) {
    std::fs::create_dir_all(pid_path.parent().unwrap()).unwrap();
    std::fs::write(pid_path, serde_json::to_string(info).unwrap()).unwrap();
}

/// A one-link index identity with these `dev:ino` strings.
pub(super) fn identity(dir: &str, db: &str) -> Option<IndexIdentity> {
    Some(IndexIdentity {
        dir_id: dir.into(),
        db_id: db.into(),
        db_links: 1,
    })
}
