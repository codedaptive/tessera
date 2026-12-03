//! `fresh_checkpoint`: the checkpoint a `--fresh` wait reports (fork 4fdda779 checkpoint.ts:249-263, checkpointOf;
//! :320-376, waitForFreshTracked).

use ::repo_state::Vcs;
use ::server_core::protocol::FreshSync;
use ::tool_support::checkpoint::{checkpoint_of_wait, wait_for_fresh, AnswerCheckpoint};
use std::path::Path;

/// The fork's `DEFAULT_POLL_MS` (checkpoint.ts:52): the pause between syncs that left files pending.
const POLL_MS: u64 = 250;

/// `wait_for_fresh` over `measure`, each round syncing `root` through `fresh_sync.sync_within` with the time left
/// of `timeout_ms`, then the checkpoint it ended at (`checkpoint_of_wait`, head and dirty read through `vcs`). Lock
/// contention retries after a poll until the bound, which ends the wait timed out, as does a sync still running
/// at the bound (it keeps running in the builder). Err is why a sync failed, or that the handle has no builder
/// while files are pending: the command's error, not a checkpoint. Time comes only from `clock_ms` and passes
/// only through `sleep_ms`.
pub(crate) fn fresh_checkpoint(
    root: &Path,
    vcs: &dyn Vcs,
    measure: &mut dyn FnMut() -> Option<usize>,
    fresh_sync: &dyn FreshSync,
    timeout_ms: u64,
    clock_ms: &dyn Fn() -> u64,
    sleep_ms: &mut dyn FnMut(u64),
) -> Result<AnswerCheckpoint, String> {
    let mut wait = wait_for_fresh(
        measure,
        Some(&mut |left| fresh_sync.sync_within(root, left)),
        timeout_ms,
        POLL_MS,
        clock_ms,
        sleep_ms,
    );
    match wait.sync_error.take() {
        Some(why) => Err(why),
        None => Ok(checkpoint_of_wait(root, vcs, wait)),
    }
}
