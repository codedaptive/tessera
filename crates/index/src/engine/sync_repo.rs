//! `sync_repo`: bring the index of a repository root in step with the whole tree on disk.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::heal_zero_node_rows::heal_zero_node_rows;
use super::job_mark::JobMark;
use super::never_parsed::never_parsed;
use super::scope_digest::scope_digest;
use ::repo_state::engine::merge_candidates::merge_candidates;
use super::run_sync::run_sync;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use ::source_files::{scan_directory, SourceStat};
use ::store::Store;
use ::store::StoreError;
use crate::now_ms;
use crate::IndexOptions;
use crate::IndexProgress;
use ::search::SearchSink;
use crate::SyncResult;

/// The fork's `sync` without named paths: a whole-tree reconcile against disk, never against git. Discovery lists
/// the files to index (`scan_directory` with `options.scan`), then the sync's incomplete mark is opened (`JobMark`,
/// server spec rule 56; set at once on an index that is not complete) and wiped zero-node rows are healed under it,
/// the mark set before the first delete, before loading tracked records with `all_files`
/// (`4fdda779`, `src/extraction/index.ts`:3885-3894). Healing runs even when already cancelled. Every discovered or
/// tracked path is classified: added, modified, removed or unchanged. A regular file with matching size and nonzero
/// whole-ms mtime skips reading; otherwise a matching hash refreshes a changed stat. A tracked grammar-load failure
/// or cancelled extraction (`never_parsed`) bypasses both shortcuts and is re-extracted even when its bytes match.
/// Removed files' rows are deleted, added and modified files are extracted again and their rows replaced; unless
/// `options.resolve` is off, the changed files' pending references are resolved, then after that pass ran, edges and
/// parked references under changed definition names are reopened (`rebind_step`) and every reference still pending
/// is resolved (`sweep_step`), and when synthesis is pending (marked before `run_sync`'s first write, or by a removed,
/// changed or reopened file synthesis read or wrote) it is rerun (`refresh_step`); search receives changed files after
/// the store's commits (see `run_sync`).
/// An absent scan uses zero-config settings here; only project entry points load `codegraph.json`.
/// A sync that owns its job (`IndexOptions::job_step` off) with `options.git` and no `options.scope_digest` first reads
/// the scope digest (`scope_digest`, server spec rule 11), before its walk reads scope, and its finish records it.
///
/// `options` are a cold build's: threads, window, `files_per_batch`, `indexed_at` (the clock read once when
/// `None`), resolve, `resolve_batch`, git. `progress` is called on this thread, `cancel` stops after the file being
/// handed over, and the files being extracted at their next check point (one handed over after that is recorded `Failed` with `kernel_cancelled`),
/// as in `index_repo`. Errors: a store read or write before resolution, or while reopening references
/// or rerunning synthesis after it, that fails ends the sync with that error; a file's own failure never does; a store error during resolution is `ResolutionOutcome::Failed` in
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
    let owned = options
        .git
        .filter(|_| options.scope_digest.is_none() && !options.job_step)
        .map(|vcs| IndexOptions { scope_digest: Some(scope_digest(vcs, root)), ..options.clone() });
    let options = owned.as_ref().unwrap_or(options);
    let scan = options.scan.clone().unwrap_or_default();
    let paths = scan_directory(root, &scan);
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    let mut mark = JobMark::open(store, indexed_at, options.job_step)?;
    heal_zero_node_rows(store, &mut || mark.mark(true))?;
    let records = store.all_files()?;
    let files_checked = paths.len();
    let candidates = merge_candidates(paths.clone(), records.into_iter().map(|record| {
        let never_parsed = never_parsed(&record);
        (record.path, record.content_hash, Some(SourceStat { size: record.size, modified_at: record.modified_at }), never_parsed)
    }).collect());
    let run = SyncRun {
        root,
        store,
        options,
        indexed_at,
        cancel,
        started,
    };
    run_sync(
        &run,
        SyncScope {
            candidates,
            files_checked,
            scanned: Some(paths),
            full: true,
        },
        mark,
        search,
        progress,
    )
}
