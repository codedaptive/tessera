//! `SyncRun::cancelled`: whether the caller has asked the sync to stop.

use std::sync::atomic::Ordering;

use super::sync_run::SyncRun;

impl SyncRun<'_> {
    /// True once the caller's cancel flag is set; false without one.
    pub(super) fn cancelled(&self) -> bool {
        self.cancel.is_some_and(|flag| flag.load(Ordering::SeqCst))
    }
}
