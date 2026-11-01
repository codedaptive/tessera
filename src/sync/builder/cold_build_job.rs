//! `cold_build_job`: the body of a `cold-build` job.

use std::path::Path;

use super::hold_search::settle_search;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use crate::server::writer::{release_writer_lock, try_acquire_writer_lock, WriterAcquire, REBUILD_LOCK_FILE};
use crate::store::location::database_path;
use crate::store::{Store, StoreError};
use crate::sync::{
    classify_store_error, index_repo, is_sink_warning, sink_warning, IndexOptions, IndexResult, NoSearchSink,
    ResolutionOutcome, SearchSink, WatchSyncError,
};
use crate::tools::search::corpus::SearchWriter;

/// File bundles per store transaction in a cold build: the store's advised bound for a bulk load
/// (`docs/lanes/store.md`, "Bulk load": 166 s down to 40 s at 200k nodes). Syncs keep one file per transaction, so
/// a reader never waits long behind an edit.
pub(super) const COLD_BUILD_FILES_PER_BATCH: usize = 200;

/// Builds the index of `root` from nothing (`index_repo`) with `rebuild.pid` taken in mode `cold-build`, so no other
/// process's hold opens the root while it is half written (this builder's own `ensure` answers `building` from its
/// `building` set until the job ends). References are resolved as `IndexOptions` resolves by default. Whatever the
/// outcome the root stops counting as building; a build that failed (a store error, or a build whose result is not
/// a success, such as a resolution a store error stopped) is remembered, so `ensure` answers `none` for it until this
/// builder restarts (the fork's `BuilderSeedHost.failed`). Another live process holding `rebuild.pid` is contention,
/// not a failed build.
pub(super) fn cold_build_job(shared: &ServiceShared, root: &str) -> Result<(), WatchSyncError> {
    let path = Path::new(root);
    let outcome = build(shared, path);
    let mut state = shared.lock();
    let key = root_key(path);
    state.building.remove(&key);
    if matches!(outcome, Err(WatchSyncError::Failed(_))) {
        state.failed_builds.insert(key);
    }
    drop(state);
    shared.notify();
    outcome
}

/// The build itself, between taking and freeing `rebuild.pid`. The search sidecar beside the index is rebuilt and
/// stamped at the end of the build (`index_repo`) through a writer opened for the build and dropped after it; a sidecar
/// that could not be opened or rebuilt is a warning, never a failed build, and one a failed call or a build stopped by
/// a store error left behind is discarded (`settle_search`) so the root's first sync rebuilds it. The result's warnings
/// are logged, since the job keeps no result.
fn build(shared: &ServiceShared, root: &Path) -> Result<(), WatchSyncError> {
    match try_acquire_writer_lock(root, "cold-build", REBUILD_LOCK_FILE) {
        Ok(WriterAcquire::Acquired { .. }) => {}
        Ok(WriterAcquire::Taken { .. }) => {
            return Err(WatchSyncError::LockUnavailable("another process holds rebuild.pid".into()));
        }
        Err(e) => return Err(WatchSyncError::Failed(format!("could not take rebuild.pid: {e}"))),
    }
    let built = (|| {
        let db_path = database_path(root);
        let store = Store::open_writer_with_busy_timeout(&db_path, shared.options.timing.store_busy_timeout)?;
        let (mut search, opened) = match SearchWriter::open(&db_path) {
            Ok(writer) => (Some(writer), None),
            Err(err) => (None, Some(sink_warning("open", &err))),
        };
        let mut no_search = NoSearchSink;
        let sink: &mut dyn SearchSink = match search.as_mut() {
            Some(writer) => writer,
            None => &mut no_search,
        };
        let options = IndexOptions { files_per_batch: COLD_BUILD_FILES_PER_BATCH, ..IndexOptions::default() };
        let indexed = index_repo(root, &store, &options, sink, &mut |_| {}, None);
        let closed = store.close();
        let mut result = match indexed {
            Ok(result) => result,
            Err(e) => {
                // A build that stopped on a store error rebuilt nothing: drop the sidecar this open may have created.
                let (_, discarded) = settle_search(search, &db_path, true);
                discarded.iter().for_each(|warning| shared.log(&format!("{}: {warning}", root.display())));
                return Err(e);
            }
        };
        result.warnings.splice(0..0, opened);
        let behind = result.warnings.iter().any(|warning| is_sink_warning(warning));
        let (_, discarded) = settle_search(search, &db_path, behind);
        result.warnings.extend(discarded);
        closed.map(|()| result)
    })();
    release_writer_lock(root, REBUILD_LOCK_FILE);
    if let Ok(result) = &built {
        result.warnings.iter().for_each(|warning| shared.log(&format!("{}: {warning}", root.display())));
    }
    build_outcome(built)
}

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
