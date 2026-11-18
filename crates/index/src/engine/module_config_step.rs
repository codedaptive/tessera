//! `module_config_step`: reopen the languages whose module-config files changed since the index was stamped.

use std::collections::HashSet;

use super::open_synthesis::open_synthesis;
use super::plan_rebind::plan_rebind;
use super::sync_run::SyncRun;
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::resolve_base::module_config::{
    changed_module_configs, module_config_languages, module_config_snapshot, MODULE_CONFIG_METADATA_KEY,
};
use ::resolve_base::store_context::StoreContext;
use ::store::StoreError;

/// The fork's module-config check on every sync (fork `4fdda779`, `src/index.ts`:1324-1345): the snapshot of the
/// config files resolution reads (`module_config_snapshot`, keeping the stored snapshot's keys) is compared with the
/// one stored under `MODULE_CONFIG_METADATA_KEY` (`changed_module_configs`; none stored compares as nothing changed).
/// On a change, synthesis is marked pending (`open_synthesis`, unconditionally as the fork does), and for each
/// language the changed files govern (`module_config_languages`) every resolution edge from that language's nodes
/// is turned back into its pending reference (`plan_rebind` with no file skipped, then
/// `replace_edges_with_references`) and its parked references are requeued: the fork's
/// `resurrectResolutionEdgesForLanguage` (`src/extraction/index.ts`:3688-3703). An unstamped edge stays, as there.
/// The sync's sweep resolves what this reopened. A snapshot that differs from the stored one, or the first one on an
/// index without, is written here, before resolution (the fork writes it after the sync,
/// `stampModuleConfigSnapshotIfMoved` :1875, so the files resolution read join it; this does not); that write is
/// advisory, as the fork's stamp (:1027-1033), so its error is dropped.
/// With resolution off (`IndexOptions::resolve`) it does nothing, a Tessera choice: the fork's sync always resolves,
/// and reopening or stamping here would spend the change before any sync resolves it, so the next resolving sync
/// still sees the snapshot move.
/// Returns whether a config changed; a store error while reading or reopening is returned.
pub(super) fn module_config_step(run: &SyncRun, pending: &mut bool) -> Result<bool, StoreError> {
    if !run.options.resolve {
        return Ok(false);
    }
    let stored = run.store.metadata(MODULE_CONFIG_METADATA_KEY)?;
    let now = module_config_snapshot(&StoreContext::new(run.store, run.root), stored.as_deref());
    let changed = changed_module_configs(stored.as_deref(), &now);
    if !changed.is_empty() {
        open_synthesis(pending, || Ok(true), || run.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at))?;
        for language in module_config_languages(&changed) {
            let (ids, references) =
                plan_rebind(run.store.resolution_edges_by_source_language(language)?, &HashSet::new());
            if !references.is_empty() {
                run.store.replace_edges_with_references(&ids, &references)?;
            }
            run.store.requeue_parked_references_by_language(language, None)?;
        }
    }
    if stored.as_deref() != Some(now.as_str()) {
        let _ = run.store.set_metadata(MODULE_CONFIG_METADATA_KEY, &now, run.indexed_at);
    }
    Ok(!changed.is_empty())
}
