//! `SyncRace`: one sync raced against the `--fresh` bound (fork 4fdda779 checkpoint.ts:357-366).

use super::fresh_sync_failure::FreshSyncFailure;
use std::sync::mpsc::Receiver;

/// `Done`: the sync's outcome came within the bound. `StillRunning`: the bound passed first; the receiver yields
/// the outcome when the sync ends.
pub(crate) enum SyncRace {
    Done(Result<(), FreshSyncFailure>),
    StillRunning(Receiver<Result<(), FreshSyncFailure>>),
}
