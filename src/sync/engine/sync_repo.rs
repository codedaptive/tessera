//! `sync_repo`: bring the index of a repository root in step with the whole tree on disk.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::run_sync::run_sync;
use super::sync_candidate::SyncCandidate;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use crate::extract::scan_directory;
use crate::store::{Store, StoreError};
use crate::sync::{now_ms, IndexOptions, IndexProgress, SearchSink, SyncResult};

/// The fork's `sync` without named paths: a whole-tree reconcile against disk, never against git. Discovery lists
/// the files to index (`scan_directory` with `options.scan`); every one of them, and every file the store records
/// (`file_hashes`) that discovery no longer lists, is classified by its content hash: added, modified, removed or
/// unchanged. Removed files' rows are deleted, added and modified files are extracted again and their rows
/// replaced, the pending references are resolved unless `options.resolve` is off, and `search` gets one batch after
/// the store's commits (see `run_sync`). Unchanged files cost a read and a hash, nothing more.
///
/// `options` are a cold build's: threads, window, `files_per_batch`, `indexed_at` (the clock read once when
/// `None`), resolve, `resolve_batch`, git. `progress` is called on this thread, `cancel` stops after the file being
/// handed over, as in `index_repo`. Errors: a store read or write before resolution that fails ends the sync with
/// that error; a file's own failure never does; a store error during resolution is `ResolutionOutcome::Failed` in
/// the result, with `success` false.
pub fn sync_repo(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, StoreError> {
    let started = Instant::now();
    let mut tracked: BTreeMap<String, String> = store.file_hashes()?.into_iter().collect();
    let paths = scan_directory(root, &options.scan);
    let files_checked = paths.len();
    let mut candidates: Vec<SyncCandidate> = paths
        .into_iter()
        .map(|path| {
            let tracked_hash = tracked.remove(&path);
            SyncCandidate { path, tracked_hash, in_scope: true }
        })
        .collect();
    candidates.extend(tracked.into_iter().map(|(path, hash)| SyncCandidate {
        path,
        tracked_hash: Some(hash),
        in_scope: false,
    }));
    candidates.sort_by(|a, b| a.path.cmp(&b.path));
    candidates.dedup_by(|a, b| a.path == b.path);
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    let run = SyncRun { root, store, options, indexed_at, cancel, started };
    run_sync(&run, SyncScope { candidates, files_checked, full: true }, search, progress)
}
