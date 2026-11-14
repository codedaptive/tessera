//! `build_outcome`: what a cold build's result makes of its job.

use ::index::IndexResult;
use ::index::ResolutionOutcome;
use ::store::StoreError;
use ::watch_sync::classify_store_error;
use ::watch_sync::WatchSyncError;

/// What a build's result makes of the job: a success is done; a result that is not a success (a resolution a store
/// error stopped, a build that did not run to the end) or a store error is a failed build, with why.
pub(super) fn build_outcome(built: Result<IndexResult, StoreError>) -> Result<(), WatchSyncError> {
    let failed = |why: String| WatchSyncError::Failed(format!("the cold build failed: {why}"));
    match built {
        Ok(result) if result.success => Ok(()),
        Ok(result) => Err(failed(match result.resolution {
            ResolutionOutcome::Failed { error } => format!("resolution stopped: {error}"),
            _ => "it did not run to the end".to_string(),
        })),
        Err(e) => Err(failed(classify_store_error(&e).message().to_string())),
    }
}
