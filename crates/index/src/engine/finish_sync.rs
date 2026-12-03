//! `finish_sync`: a successful sync's closing metadata, written as the job's finish when the sync set its mark.

use super::close_index_state::close_index_state;
use super::module_config_stamp_step::module_config_stamp_step;
use super::sync_run::SyncRun;
use crate::{finish_git_index_state, GitIndexSnapshot, SyncResult};
use ::repo_state::Vcs;
use ::resolve_base::module_config::{resolved_module_config_snapshot, MODULE_CONFIG_METADATA_KEY};
use ::resolve_base::store_context::StoreContext;
use ::store::{StoreBatch, StoreError};

/// The end of a sync (server spec rules 52 and 56). A sync that did not succeed (cancelled, or resolution failed)
/// finishes nothing: an incomplete mark it set stays. A successful sync collects, in this order: on a whole-tree sync
/// (`full`), the repair of a killed full index's `indexing` state (`close_index_state`); with `git`, the git state (a
/// full write when `full`, with `result.failed` as retries); and with resolution on, the module-config snapshot taken
/// again so the files resolution read join it (`module_config_stamp_step`).
///
/// A sync that owns its job and set the mark (`marked`, `JobMark`) writes them all in one `Store::finish_index_job`
/// with no rows, stamped `run.indexed_at`, which raises the write count, clears the incomplete mark and moves
/// `Store::revision`; its error is returned. A sync that is one step of its caller's job (`IndexOptions::job_step`),
/// or an owned sync that set no mark (it wrote no row, and the index stands at its last finished job), writes each
/// pair with `Store::set_metadata`, advisory, its errors dropped, and writes no finish: the count, the mark and
/// `Store::revision` stay.
/// Returns whether the finish moved `Store::revision`, so the search sidecar is stamped even with no file to send.
pub(super) fn finish_sync(
    run: &SyncRun,
    full: bool,
    git: Option<(&dyn Vcs, &GitIndexSnapshot)>,
    result: &SyncResult,
    marked: bool,
) -> Result<bool, StoreError> {
    if !result.success {
        return Ok(false);
    }
    let mut pairs: Vec<(&str, String)> = Vec::new();
    if let Some((key, value)) = full.then(|| close_index_state(run.store)).flatten() {
        pairs.push((key, value.to_string()));
    }
    if let Some((vcs, snapshot)) = git {
        pairs.extend(finish_git_index_state(vcs, run.root, snapshot, full, &result.failed));
    }
    module_config_stamp_step(
        run.options.resolve,
        || run.store.metadata(MODULE_CONFIG_METADATA_KEY),
        |prev| resolved_module_config_snapshot(&StoreContext::new(run.store, run.root), prev),
        |now| pairs.push((MODULE_CONFIG_METADATA_KEY, now.to_string())),
    );
    if run.options.job_step || !marked {
        advisory(run, &pairs);
        return Ok(false);
    }
    let metadata: Vec<(&str, &str)> = pairs.iter().map(|(key, value)| (*key, value.as_str())).collect();
    run.store.finish_index_job(&StoreBatch::default(), &metadata, run.indexed_at)?;
    Ok(true)
}

/// Writes each pair with `Store::set_metadata`, which moves no revision; a write error is dropped.
fn advisory(run: &SyncRun, pairs: &[(&str, String)]) {
    for (key, value) in pairs {
        let _ = run.store.set_metadata(key, value, run.indexed_at);
    }
}
