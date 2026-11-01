//! `sync_job`: the body of a `sync`, `catch-up` or `watch-sync` job.

use std::path::Path;

use super::hold_search::{compact_search, open_hold_search, put_back_search, settle_search};
use super::lock_unavailable::lock_unavailable;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use crate::server::writer::mark_writer_ready;
use crate::store::location::database_path;
use crate::sync::{
    is_sink_warning, sync_with_store, ChangeSet, IndexOptions, JobKind, NoSearchSink, QueuedJob, SearchSink, SyncResult,
    WatchSyncError,
};

/// Syncs the job's root through its hold's store (`sync_with_store`): a `watch-sync` the paths it names, every
/// other kind (and a `watch-sync` with no paths, a watcher's full rescan) the whole tree, one file per transaction.
/// Refused when the hold was released or is another process's (the fork's `openGraph`), and `LockUnavailable`
/// when another process owns the root's writes now (`lock_unavailable`). A catch-up that ran marks `writer.pid`
/// ready, as the fork's does.
///
/// The search sidecar gets each batch after the store's commits, through the hold's writer: taken out of the hold for
/// the job, opened with the startup check on the hold's first sync (`open_hold_search`), and put back afterwards unless
/// the sidecar fell behind the store (a sidecar call failed, or the sync stopped on an error after some of its
/// commits), when it is discarded instead (`settle_search`), or the hold was released meanwhile. After a sync whose
/// sidecar calls all succeeded, a delta past its bound is compacted (`compact_search`); a failed compaction is a
/// sidecar failure too. A sidecar failure never fails the sync: it is a warning in the result. The result's warnings
/// are logged, since no reply carries them.
pub(super) fn sync_job(shared: &ServiceShared, job: &QueuedJob) -> Result<SyncResult, WatchSyncError> {
    let path = Path::new(&job.root);
    let key = root_key(path);
    let held = {
        let state = shared.lock();
        let hold = state.holds.get(&key).filter(|hold| !hold.closed && hold.owner);
        hold.and_then(|hold| Some((hold.store.clone()?, hold.generation)))
    };
    let Some((store, generation)) = held else {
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
    let db_path = database_path(path);
    let kept = shared.lock().hold_mut(&key, generation).and_then(|hold| hold.search.take());
    let (mut search, opened) = match kept {
        Some(writer) => (Some(writer), None),
        None => open_hold_search(&store, &db_path),
    };
    let mut no_search = NoSearchSink;
    let sink: &mut dyn SearchSink = match search.as_mut() {
        Some(writer) => writer,
        None => &mut no_search,
    };
    let result = match sync_with_store(path, &store, &changes, &IndexOptions::default(), None, sink) {
        Ok(mut result) => {
            result.warnings.splice(0..0, opened);
            if !result.warnings.iter().any(|warning| is_sink_warning(warning)) {
                result.warnings.extend(search.as_mut().and_then(|writer| compact_search(&store, writer)));
            }
            let behind = result.warnings.iter().any(|warning| is_sink_warning(warning));
            let (kept, discarded) = settle_search(search, &db_path, behind);
            result.warnings.extend(discarded);
            put_back_search(shared, &key, generation, kept);
            result
        }
        Err(e) => {
            // The store may hold commits of this sync the sidecar never got, and no later sync sends them again.
            let (_, discarded) = settle_search(search, &db_path, true);
            discarded.iter().for_each(|warning| shared.log(&format!("{}: {warning}", job.root)));
            return Err(e);
        }
    };
    if job.kind == JobKind::CatchUp {
        if let Err(e) = mark_writer_ready(path) {
            shared.log(&format!("could not mark the writer of {} ready: {e}", job.root));
        }
        let changed = result.added.len() + result.modified.len() + result.removed.len();
        if changed > 0 {
            shared.log(&format!("Caught up {changed} file(s) changed since last run in {}", job.root));
        }
    }
    result.warnings.iter().for_each(|warning| shared.log(&format!("{}: {warning}", job.root)));
    Ok(result)
}
