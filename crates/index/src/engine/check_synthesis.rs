//! `check_synthesis`: whether one file a sync writes, removes or reopens makes its synthesis due.

use super::open_synthesis::open_synthesis;
use super::sync_run::SyncRun;
use ::resolve::synthesis::file_opens_synthesis;
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::store::StoreError;

/// `open_synthesis` for `path` (fork `4fdda779`, `src/index.ts`:1240-1245): unless `pending` is already set, asks
/// `file_opens_synthesis` with the file's new `content` (`None` for a removal or a reopen) and, on a yes, sets
/// `SYNTHESIS_PENDING_KEY` to `"1"` at `run.indexed_at`. Called before the file's rows are replaced or deleted:
/// the store deletes the file's synthesis-input row with them.
pub(super) fn check_synthesis(
    run: &SyncRun,
    pending: &mut bool,
    path: &str,
    content: Option<&str>,
) -> Result<(), StoreError> {
    open_synthesis(
        pending,
        || file_opens_synthesis(run.store, path, content),
        || run.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at),
    )
}
