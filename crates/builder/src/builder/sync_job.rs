//! `sync_job`: the body of a `sync`, `catch-up` or `watch-sync` job.

use std::path::Path;

use super::hold_search::put_back_search;
use super::lock_unavailable::lock_unavailable;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use ::host_lock::writer::mark_writer_ready;
use ::index::project_index::sync_project_with_store;
use ::watch_sync::classify_store_error;
use ::watcher::ChangeSet;
use ::index::IndexOptions;
use crate::JobKind;
use crate::QueuedJob;
use ::index::SyncResult;
use ::watch_sync::WatchSyncError;

/// Syncs through the shared project composition with this job's retained store and search writer: a `watch-sync`
/// the paths it names, every other kind (and a `watch-sync` with no paths) the whole tree, one file per transaction.
/// Refused when the hold was released or is another process's, and `LockUnavailable` when another process owns
/// the root's writes now. A catch-up that ran marks `writer.pid` ready, as the fork's does.
///
/// The shared composition opens/checks search only when the hold has no writer, compacts a healthy sidecar delta
/// when due, and discards one that fell behind the store. This job returns a healthy writer to its original hold
/// only if that generation remains open (`put_back_search`). Sidecar failures are warnings, never failed syncs;
/// the job logs result warnings and failed-discard diagnostics, since no reply carries them.
pub(super) fn sync_job(
    shared: &ServiceShared,
    job: &QueuedJob,
) -> Result<SyncResult, WatchSyncError> {
    let path = Path::new(&job.root);
    let key = root_key(path);
    let held = {
        let state = shared.lock();
        let hold = state
            .holds
            .get(&key)
            .filter(|hold| !hold.closed && hold.owner);
        hold.and_then(|hold| Some((hold.store.clone()?, hold.generation)))
    };
    let Some((store, generation)) = held else {
        return Err(WatchSyncError::Failed(format!(
            "{} was released by the index builder",
            job.root
        )));
    };
    if let Some(busy) = lock_unavailable(path) {
        return Err(busy);
    }
    let changes = if job.kind == JobKind::WatchSync && !job.paths.is_empty() {
        ChangeSet {
            changed: job.paths.clone(),
            ..ChangeSet::default()
        }
    } else {
        ChangeSet {
            full_rescan: true,
            ..ChangeSet::default()
        }
    };
    let mut search = shared
        .lock()
        .hold_mut(&key, generation)
        .and_then(|hold| hold.search.take());
    let result = match sync_project_with_store(
        path,
        &store,
        &mut search,
        &changes,
        &IndexOptions::default(),
        &mut |_| {},
        None,
    ) {
        Ok(result) => {
            put_back_search(shared, &key, generation, search);
            result
        }
        Err(error) => {
            error
                .warnings
                .iter()
                .for_each(|warning| shared.log(&format!("{}: {warning}", job.root)));
            return Err(classify_store_error(&error.error));
        }
    };
    if job.kind == JobKind::CatchUp {
        if let Err(e) = mark_writer_ready(path) {
            shared.log(&format!(
                "could not mark the writer of {} ready: {e}",
                job.root
            ));
        }
        let changed = result.added.len() + result.modified.len() + result.removed.len();
        if changed > 0 {
            shared.log(&format!(
                "Caught up {changed} file(s) changed since last run in {}",
                job.root
            ));
        }
    }
    result
        .warnings
        .iter()
        .for_each(|warning| shared.log(&format!("{}: {warning}", job.root)));
    Ok(result)
}
