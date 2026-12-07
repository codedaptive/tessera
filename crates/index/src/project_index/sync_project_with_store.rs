//! `sync_project_with_store`: shared sync composition for one-shot and retained writers.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::{compact_search, open_hold_search, settle_search, ProjectIndexError};
use ::store::Store;
use crate::engine::scope_digest;
use crate::is_sink_warning;
use crate::sync_paths;
use ::watcher::ChangeSet;
use crate::IndexOptions;
use crate::IndexProgress;
use crate::NoSearchSink;
use ::search::SearchSink;
use crate::SyncResult;
use ::search::search::corpus::SearchWriter;

/// Borrows the caller's store and takes/returns its search writer without closing the store. Opens and checks search
/// only when no writer is retained. Named changes stay partial; `full_rescan` uses the whole-tree engine. A healthy
/// sidecar delta is compacted when due; a search or engine error triggers discard, with a warning if discard fails.
/// The caller keeps generation/ownership policy and decides whether to retain or drop the returned writer.
/// Search opens and cleanup use `store.path()`; `root` is only the project scan root. A retained search writer
/// must belong to this same store's database path: the caller keeps that pair coherent across calls.
/// An absent scan override loads `root`'s config once per call; an explicit scan replaces it, even when empty.
/// A whole-tree sync (`full_rescan`) that owns its job (`job_step` off) with `options.git` reads the scope digest
/// (`scope_digest`) here, before that config, and its finish records it (`sync_repo` reads it for an owned whole-tree
/// sync with git that arrives without one). A named sync and a job step keep the stored digest; an owned whole-tree
/// sync without git empties a non-empty one.
pub fn sync_project_with_store(
    root: &Path,
    store: &Store,
    search: &mut Option<SearchWriter>,
    changes: &ChangeSet,
    options: &IndexOptions<'_>,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, ProjectIndexError> {
    let db_path = store.path();
    let (mut writer, opened) = match search.take() {
        Some(writer) => (Some(writer), None),
        None => open_hold_search(store, db_path),
    };
    let mut no_search = NoSearchSink;
    let sink: &mut dyn SearchSink = match writer.as_mut() {
        Some(writer) => writer,
        None => &mut no_search,
    };
    let owned_whole_tree = changes.full_rescan && !options.job_step;
    let scope_digest = options.git.filter(|_| owned_whole_tree).map(|vcs| scope_digest(vcs, root));
    let options = IndexOptions {
        scope_digest,
        scan: Some(::watcher::project_index::project_scan_config(root, options.scan.as_ref())),
        ..options.clone()
    };
    let mut result = match sync_paths(root, store, changes, &options, None, sink, progress, cancel) {
        Ok(result) => result,
        Err(error) => {
            // Store commits may have succeeded without their sidecar batches; the next open must rebuild.
            let (_, discarded) = settle_search(writer, db_path, true);
            return Err(ProjectIndexError {
                error,
                warnings: discarded.into_iter().collect(),
            });
        }
    };
    result.warnings.splice(0..0, opened);
    if !result
        .warnings
        .iter()
        .any(|warning| is_sink_warning(warning))
    {
        result.warnings.extend(
            writer
                .as_mut()
                .and_then(|writer| compact_search(store, writer)),
        );
    }
    let behind = result
        .warnings
        .iter()
        .any(|warning| is_sink_warning(warning));
    let (kept, discarded) = settle_search(writer, db_path, behind);
    result.warnings.extend(discarded);
    *search = kept;
    Ok(result)
}
