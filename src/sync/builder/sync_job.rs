//! `sync_job`: the body of a `sync`, `catch-up` or `watch-sync` job.

use std::path::Path;
use std::sync::Arc;

use super::lock_unavailable::lock_unavailable;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use crate::server::writer::mark_writer_ready;
use crate::sync::{sync_with_store, ChangeSet, IndexOptions, JobKind, NoSearchSink, QueuedJob, SyncResult, WatchSyncError};

/// Syncs the job's root through its hold's store (`sync_with_store`): a `watch-sync` the paths it names, every
/// other kind (and a `watch-sync` with no paths, a watcher's full rescan) the whole tree, one file per transaction.
/// Refused when the hold was released or is another process's (the fork's `openGraph`), and `LockUnavailable`
/// when another process owns the root's writes now (`lock_unavailable`). A catch-up that ran marks `writer.pid`
/// ready, as the fork's does.
pub(super) fn sync_job(shared: &ServiceShared, job: &QueuedJob) -> Result<SyncResult, WatchSyncError> {
    let path = Path::new(&job.root);
    let store: Option<Arc<_>> = {
        let state = shared.lock();
        let hold = state.holds.get(&root_key(path)).filter(|hold| !hold.closed && hold.owner);
        hold.and_then(|hold| hold.store.clone())
    };
    let Some(store) = store else {
        return Err(WatchSyncError::Failed(format!("{} was released by the index builder", job.root)));
    };
    if let Some(busy) = lock_unavailable(path) {
        return Err(busy);
    }
    let changes = if job.kind == JobKind::WatchSync && !job.paths.is_empty() {
        ChangeSet { changed: job.paths.clone(), ..ChangeSet::default() }
    } else {
        ChangeSet { full_rescan: true, ..ChangeSet::default() }
    };
    let result = sync_with_store(path, &store, &changes, &IndexOptions::default(), None, &mut NoSearchSink)?;
    if job.kind == JobKind::CatchUp {
        if let Err(e) = mark_writer_ready(path) {
            shared.log(&format!("could not mark the writer of {} ready: {e}", job.root));
        }
        let changed = result.added.len() + result.modified.len() + result.removed.len();
        if changed > 0 {
            shared.log(&format!("Caught up {changed} file(s) changed since last run in {}", job.root));
        }
    }
    Ok(result)
}
