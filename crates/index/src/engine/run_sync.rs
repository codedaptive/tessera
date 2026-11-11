//! `run_sync`: reconcile a sync's candidates and bring the store, then the search sidecar, in step.

use std::collections::HashSet;

use super::definition_delta::definition_delta;
use super::definition_pairs::definition_pairs;
use super::rebind_step::rebind_step;
use super::reconcile::reconcile;
use super::reextract::reextract;
use super::refresh_stats::refresh_stats;
use super::remove_files::remove_files;
use super::sync_framework_names::sync_framework_names;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use ::store::StoreError;
use crate::begin_git_index_state;
use crate::elapsed_ms;
use crate::finish_git_index_state;
use crate::new_index_result;
use crate::notify_search;
use crate::pool_shape;
use crate::resolve_step;
use crate::IndexPhase;
use crate::IndexProgress;
use crate::ResolutionOutcome;
use ::search::SearchSink;
use crate::SyncResult;

/// Why a sync that changed nothing did not resolve. References still pending from an earlier run that did not
/// resolve (turned off, cancelled or failed) are tried by the next sync that writes or removes a file.
const NOTHING_CHANGED: &str = "nothing changed: no file was written or removed, so no reference can bind differently";

/// The fork's `sync` after its walk: with `options.git`, the git state is begun (a full write when `scope.full`);
/// the candidates are classified (`reconcile`); unless cancelled, stats for matching hashes are refreshed
/// (`refresh_stats`) before removed files leave the index (`remove_files`). Unless cancelled, with files to
/// extract, framework detection uses discovery's paths or the remaining stored paths plus additions
/// (`sync_framework_names`; fork `4fdda779`, `src/extraction/index.ts`:2424,4054-4058). Added and modified files
/// are extracted again (`reextract`), each write one transaction that deletes the old rows and
/// writes the new ones. Edges into a removed or replaced file from another file this sync removes or extracts
/// again are dropped, not moved or resurrected: their source nodes go in this sync (a file a cancelled sync did not
/// reach keeps its old rows without those edges, and its unchanged record makes the next sync covering it extract
/// it again). Unless `options.resolve` is off, resolution runs over the pending references with the cold build's
/// call (`resolve_step`). The (file, name) pairs of the removed, added and modified files, sampled before removal
/// and after extraction, give the names whose definitions changed (`definition_delta`); after a resolution that
/// ran, other files' edges into nodes of those names and the parked references under them are reopened and resolved
/// again (`rebind_step`; fork `4fdda779`, `src/index.ts`:1634-1656). Then, after every store commit, `search` gets
/// the batch: a replace for each file written,
/// a remove for each file removed (`notify_search`). The git state is finished only when the sync succeeded, with
/// the failed paths as retries. Stat-only refreshes advance `Store::revision` without entering either search list;
/// a refresh-only sync sends no search batch. The sidecar's stamp then differs, and `check_search` rebuilds it on
/// startup, as documented by `notify_search`.
///
/// The pending references are what this sync wrote: a re-extracted file's references (its old reference rows,
/// pending or parked, were deleted with its other rows) and the ones resurrected from edges into removed or
/// replaced nodes, plus any an earlier run left pending. A cold build's resolution deleted the rows it resolved and
/// parked the rest, so those are not tried again, except the parked ones under a changed definition name (`rebind_step`). As in a cold build, the rows this run resolves are deleted and the
/// failures parked. A sync that wrote and removed nothing does not resolve: no reference can bind differently. A
/// store error during resolution is `ResolutionOutcome::Failed` and makes `success` false; the rows the sync wrote
/// stand. A store error while reopening is returned.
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
    if !run.cancelled() {
        refresh_stats(run.store, &plan.restat)?;
    }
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
    let rewritten: HashSet<String> = changed.iter().chain(&plan.removed).cloned().collect();
    let sampled: Vec<String> = rewritten.iter().cloned().collect();
    let before = definition_pairs(run.store, &sampled)?;
    remove_files(run, plan.removed, &rewritten, &mut result)?;
    let frameworks = sync_framework_names(run, scope.scanned, &result.added, !changed.is_empty())?;
    let written = if run.cancelled() {
        Vec::new()
    } else {
        reextract(run, &changed, &rewritten, &mut result, progress, &frameworks)?
    };
    let delta = definition_delta(&before, &definition_pairs(run.store, &sampled)?);
    result.cancelled = run.cancelled();
    result.extraction.cancelled = result.cancelled;
    result.extraction.resolution = if !result.cancelled && written.is_empty() && result.removed.is_empty() {
        ResolutionOutcome::NotRun { reason: NOTHING_CHANGED.into() }
    } else {
        resolve_step(run.store, run.root, run.options, &mut result.extraction, progress)
    };
    let fresh: HashSet<String> = changed.into_iter().collect();
    rebind_step(run, &delta, &fresh, &mut result.extraction, progress)?;
    result.success = !result.cancelled && !matches!(result.extraction.resolution, ResolutionOutcome::Failed { .. });
    result.extraction.success = result.success;
    result.failed.sort();
    result.warnings.extend(notify_search(run.store, search, &written, &result.removed));
    if let (Some((git, snapshot)), true) = (&git_state, result.success) {
        finish_git_index_state(run.store, *git, run.root, snapshot, scope.full, &result.failed, run.indexed_at)?;
    }
    result.extraction.timings.total_ms = elapsed_ms(run.started.elapsed());
    Ok(result)
}
