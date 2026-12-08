//! `finish_sync`: a successful sync's closing metadata, written as the job's finish when the sync set its mark.

use super::close_index_state::close_index_state;
use super::module_config_stamp_step::module_config_stamp_step;
use super::sync_run::SyncRun;
use crate::{finish_git_index_state, GitIndexSnapshot, SyncResult};
use crate::{INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, SCOPE_DIGEST_KEY};
use ::repo_state::Vcs;
use ::resolve_base::module_config::{resolved_module_config_snapshot, MODULE_CONFIG_METADATA_KEY};
use ::resolve_base::store_context::StoreContext;
use ::store::{Store, StoreBatch, StoreError};

/// The end of a sync (server spec rules 52 and 56). A sync that did not succeed (cancelled, or resolution failed)
/// finishes nothing: an incomplete mark it set stays. A successful sync collects, in this order: on a whole-tree sync
/// that owns its job (`full`, `IndexOptions::job_step` off), the repair of a killed full index's `indexing` state
/// (`close_index_state`) and the scope digest it read at its start (`IndexOptions::scope_digest`, under
/// `SCOPE_DIGEST_KEY`, server spec rule 11), or, when it read none (git off), an empty digest in place of a non-empty
/// stored one, so the next catch-up reads the scope as changed and reconciles the whole tree once (an absent or empty
/// one already reads as changed and is left alone); on a sync that owns its job, the not-indexed counts of its
/// whole-tree walk when given (`not_indexed`, server spec rule 46; a named sync passes none and leaves the stored
/// ones); with `git`, the git state (a full write when `full`, with `result.failed` as retries); and with resolution
/// on, the module-config snapshot, with the files resolution read (`module_config_stamp_step`). That is the sync's
/// only write of the snapshot, after the sweep, so a sync stopped before its finish leaves the stored one in place and
/// the next sync sees the same change. A step of its caller's job never closes the index state: its caller's job is
/// not finished yet, and a job cut short is never shown as finished (rule 56), so the caller's finish does it
/// (`fold_stamp` on a fold that reconciled the whole tree), and records the scope digest and the counts with it.
///
/// A sync that owns its job and set the mark (`marked`, `JobMark`) writes them all in one `Store::finish_index_job`
/// with no rows, stamped `run.indexed_at`, which raises the write count, clears the incomplete mark and moves
/// `Store::revision`; its error is returned. A sync that is one step of its caller's job (`IndexOptions::job_step`)
/// writes each pair with `Store::set_metadata`, advisory, its errors dropped: its caller's job finishes. An owned
/// sync that set no mark wrote no row on a complete index (server spec rules 52 and 56): it writes only the pairs
/// whose stored value differs, in one write that sets no mark and leaves the count (`Store::write_batch_with_metadata`
/// with no rows), its error returned; with none differing it writes nothing and the revision stays. When the git
/// start owes a clear of the stored commit and dirty set (`git_clear_owed`, `GitIndexSnapshot::clear`), the emptied
/// commit and dirty set come first and a pair the finish collected for the same key replaces them, so a whole-tree
/// sync records HEAD and a named one leaves the commit empty: until this write the index keeps the commit and dirty
/// set its last finished job recorded, under the incomplete mark when the sync set one (server spec rules 55 and 56).
/// Returns whether the finish moved `Store::revision`, so the search sidecar is stamped even with no file to send.
pub(super) fn finish_sync(
    run: &SyncRun,
    full: bool,
    git: Option<(&dyn Vcs, &GitIndexSnapshot)>,
    result: &SyncResult,
    marked: bool,
    git_clear_owed: bool,
    not_indexed: Option<&[(&'static str, String); 2]>,
) -> Result<bool, StoreError> {
    if !result.success {
        return Ok(false);
    }
    let mut pairs: Vec<(&str, String)> = Vec::new();
    if git_clear_owed {
        pairs.extend([(INDEXED_AT_COMMIT_KEY, String::new()), (INDEXED_DIRTY_PATHS_KEY, String::new())]);
    }
    if full && !run.options.job_step {
        if let Some((key, value)) = close_index_state(run.store) {
            put(&mut pairs, key, value.to_string());
        }
        match &run.options.scope_digest {
            Some(digest) => put(&mut pairs, SCOPE_DIGEST_KEY, digest.clone()),
            None if !run.store.metadata(SCOPE_DIGEST_KEY)?.unwrap_or_default().is_empty() => {
                put(&mut pairs, SCOPE_DIGEST_KEY, String::new());
            }
            None => {}
        }
    }
    if !run.options.job_step {
        for (key, value) in not_indexed.into_iter().flatten() {
            put(&mut pairs, key, value.clone());
        }
    }
    if let Some((vcs, snapshot)) = git {
        for (key, value) in finish_git_index_state(vcs, run.root, snapshot, full, &result.failed) {
            put(&mut pairs, key, value);
        }
    }
    let mut stamped = None;
    module_config_stamp_step(
        run.options.resolve,
        || run.store.metadata(MODULE_CONFIG_METADATA_KEY),
        |prev| resolved_module_config_snapshot(&StoreContext::new(run.store, run.root), prev),
        |now| stamped = Some(now.to_string()),
    );
    if let Some(now) = stamped {
        put(&mut pairs, MODULE_CONFIG_METADATA_KEY, now);
    }
    write_finish(run, &pairs, marked)
}

/// Writes `pairs` as the sync's finish: advisory for a job step, one `Store::finish_index_job` when `marked`, else one
/// unmarked write of the pairs not stored yet, or nothing. Returns whether `Store::revision` moved.
fn write_finish(run: &SyncRun, pairs: &[(&str, String)], marked: bool) -> Result<bool, StoreError> {
    if run.options.job_step {
        advisory(run, pairs);
        return Ok(false);
    }
    if marked {
        let metadata: Vec<(&str, &str)> = pairs.iter().map(|(key, value)| (*key, value.as_str())).collect();
        run.store.finish_index_job(&StoreBatch::default(), &metadata, run.indexed_at)?;
        return Ok(true);
    }
    let changed = unstored(run.store, pairs)?;
    if changed.is_empty() {
        return Ok(false);
    }
    run.store.write_batch_with_metadata(&StoreBatch::default(), &changed, run.indexed_at)?;
    Ok(true)
}

/// The pairs whose stored value is not the one in the pair; an absent key differs from every value, "" included.
fn unstored<'p>(store: &Store, pairs: &'p [(&str, String)]) -> Result<Vec<(&'p str, &'p str)>, StoreError> {
    let mut changed = Vec::new();
    for (key, value) in pairs {
        if store.metadata(key)?.as_deref() != Some(value.as_str()) {
            changed.push((*key, value.as_str()));
        }
    }
    Ok(changed)
}

/// Sets `key` to `value` in `pairs`: a later value for a key replaces the earlier one in its place.
fn put<'k>(pairs: &mut Vec<(&'k str, String)>, key: &'k str, value: String) {
    match pairs.iter_mut().find(|(held, _)| *held == key) {
        Some(pair) => pair.1 = value,
        None => pairs.push((key, value)),
    }
}

/// Writes each pair with `Store::set_metadata`, which moves no revision; a write error is dropped.
fn advisory(run: &SyncRun, pairs: &[(&str, String)]) {
    for (key, value) in pairs {
        let _ = run.store.set_metadata(key, value, run.indexed_at);
    }
}
