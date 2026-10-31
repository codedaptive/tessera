//! `run_sync`: reconcile a sync's candidates and bring the store, then the search sidecar, in step.

use super::reconcile::reconcile;
use super::reextract::reextract;
use super::remove_tracked::remove_tracked;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use crate::store::StoreError;
use crate::sync::{
    begin_git_index_state, elapsed_ms, finish_git_index_state, new_index_result, notify_search, pool_shape,
    resolve_step, IndexPhase, IndexProgress, ResolutionOutcome, SearchSink, SyncResult,
};

/// Why a sync that changed nothing did not resolve. References still pending from an earlier run without a context
/// are tried by the next sync that writes or removes a file.
const NOTHING_CHANGED: &str = "nothing changed: no file was written or removed, so no reference can bind differently";

/// The fork's `sync` after its walk: with `options.git`, the git state is begun (a full write when `scope.full`);
/// the candidates are classified (`reconcile`); removed files leave the index first (`remove_tracked`), then added
/// and modified ones are extracted again (`reextract`); resolution runs over the pending references, the
/// resurrected ones included, when a context is given (`resolve_step`, as in a cold build); then, after every store
/// commit, `search` gets the batch: a replace for each file written, a remove for each file removed
/// (`notify_search`). The git state is finished only when the sync ran to the end, with the failed paths as
/// retries.
///
/// Resolution tries every pending reference in the store, not only this sync's: the store keeps resolved references
/// pending (it has no call to delete them by row id), which is also what lets an edge another file lost to a
/// deleted target be found again. A resurrected reference therefore sits beside the original it came from; the
/// edge both resolve to is stored once. A sync that wrote and removed nothing does not resolve: no reference can
/// bind differently, and trying them all again would cost as much as a cold build's resolution.
pub(super) fn run_sync(
    run: &SyncRun,
    scope: SyncScope,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
) -> Result<SyncResult, StoreError> {
    progress(&IndexProgress { phase: IndexPhase::Scanning, current: 0, total: 0, current_file: None });
    let git_state = match run.options.git {
        Some(git) => Some((git, begin_git_index_state(run.store, git, run.root, scope.full, run.indexed_at)?)),
        None => None,
    };
    let (threads, window) = pool_shape(run.options);
    let plan = reconcile(run.root, &scope.candidates, threads, window);
    let changed: Vec<String> = plan.added.iter().chain(&plan.modified).cloned().collect();
    let mut result = SyncResult {
        success: false,
        cancelled: false,
        files_checked: scope.files_checked,
        added: plan.added,
        modified: plan.modified,
        removed: Vec::new(),
        unchanged: plan.unchanged,
        failed: plan.unreadable.iter().map(|(path, _)| path.clone()).collect(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(changed.len(), elapsed_ms(run.started.elapsed())),
        warnings: plan.unreadable.iter().map(|(path, err)| format!("could not read {path}: {err}")).collect(),
    };
    for path in plan.removed {
        if run.cancelled() {
            break;
        }
        let report = remove_tracked(run.store, &path)?;
        result.nodes_removed += report.nodes_removed;
        result.references_resurrected += report.references_resurrected;
        result.removed.push(path);
    }
    let written = if run.cancelled() { Vec::new() } else { reextract(run, &changed, &mut result, progress)? };
    result.cancelled = run.cancelled();
    result.extraction.cancelled = result.cancelled;
    result.extraction.resolution = if !result.cancelled && written.is_empty() && result.removed.is_empty() {
        ResolutionOutcome::NotRun { reason: NOTHING_CHANGED.into() }
    } else {
        resolve_step(run.store, run.options, &mut result.extraction, progress)?
    };
    result.success = !result.cancelled;
    result.extraction.success = result.success;
    result.failed.sort();
    result.warnings.extend(notify_search(run.store, search, &written, &result.removed));
    if let (Some((git, snapshot)), true) = (&git_state, result.success) {
        finish_git_index_state(run.store, *git, run.root, snapshot, scope.full, &result.failed, run.indexed_at)?;
    }
    result.extraction.timings.total_ms = elapsed_ms(run.started.elapsed());
    Ok(result)
}
