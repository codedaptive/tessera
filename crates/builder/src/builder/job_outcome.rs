//! `JobOutcome`: how one builder job ended, for whoever waits on it.

use ::index::SyncResult;
use ::watch_sync::WatchSyncError;

/// A sync job's result (`Some`), another job's success (`None`), or the failure, contention told apart from the
/// rest as the watch-sync driver needs it.
pub(super) type JobOutcome = Result<Option<SyncResult>, WatchSyncError>;
