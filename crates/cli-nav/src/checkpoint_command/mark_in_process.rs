//! `mark_in_process`: the in-process sync of one `--fresh` round, recorded as such (fork 4fdda779
//! cli.ts:165-187, finishFreshWait's `routed`).

use super::fresh_sync_failure::FreshSyncFailure;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// Sets `ran` just before `in_process` syncs `root`, and returns its outcome. An unset `ran` means only that the
/// round has not synced in process so far.
pub(crate) fn mark_in_process(
    ran: &AtomicBool,
    in_process: &dyn Fn(&Path) -> Result<(), FreshSyncFailure>,
    root: &Path,
) -> Result<(), FreshSyncFailure> {
    ran.store(true, Ordering::SeqCst);
    in_process(root)
}
