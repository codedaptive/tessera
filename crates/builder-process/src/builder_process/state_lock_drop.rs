//! `StateLock`'s drop: the builder lets go of its state folder.

use super::state_lock::StateLock;
use crate::server::lockfile::snapshot_lock;

impl Drop for StateLock {
    /// Removes `builder.pid` only while it is still the file this process created (the fork's `removePidFile`: a
    /// newer builder's file is not ours to delete).
    fn drop(&mut self) {
        if let (Some(mine), Ok(Some(now))) = (&self.mine, snapshot_lock(&self.path)) {
            if &now == mine {
                let _ = std::fs::remove_file(&self.path);
            }
        }
    }
}
