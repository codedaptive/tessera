//! `sync_paths`: bring the index in step with the files one change set names.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::job_mark::JobMark;
use super::never_parsed::never_parsed;
use super::run_sync::run_sync;
use super::scope_verdict::ScopeVerdict;
use ::repo_state::engine::sync_candidate::SyncCandidate;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use ::source_files::build_scope_ignore;
use ::source_files::ScopeIgnore;
use ::source_files::SourceStat;
use ::store::IndexCompletion;
use ::store::Store;
use ::store::StoreError;
use crate::now_ms;
use crate::sync_repo;
use ::watcher::ChangeSet;
use crate::IndexOptions;
use crate::IndexProgress;
use ::search::SearchSink;
use crate::SyncResult;

/// The fork's `sync` with scoped paths (the watcher's fast path): the paths `changes` names, added, changed and
/// removed alike (the watcher's lists are hints; disk and the store decide), are reconciled with the same per-path
/// steps as `sync_repo`, without a discovery walk. A path counts as present only when it exists and discovery would
/// keep it (the effective scan's overrides and the scope matcher), so a path the project has just excluded leaves
/// the index as a whole-tree sync would remove it. A regular file whose size and nonzero whole-ms mtime match its
/// record skips reading; otherwise a matching hash refreshes a changed stat. Grammar-load failures bypass both
/// shortcuts and are re-extracted even when their bytes match. Named-path sync never heals wiped zero-node file
/// rows. An absent scan uses zero-config settings here, never a config file load.
///
/// Every sync, named or full, first fills an empty segment vocabulary from the graph's names
/// (`Store::heal_segment_vocab_if_empty`, which needs the index lock every caller holds), before any write: the
/// sync's own node writes add vocabulary rows, so a heal after them would find it non-empty and skip the unchanged
/// names (the fork captures emptiness before its writes and backfills after, src/index.ts:1205-1212, :1852-1860).
/// The heal is advisory: its error is dropped and never fails the sync. Names this sync deletes keep their rows
/// until the next full index's prune, as the fork's incremental syncs leave them. A heal moves `Store::revision`
/// without a search batch, so a sync that then sends no batch leaves the sidecar's stamp behind and it is rebuilt on
/// its next open, as for `run_sync`'s refresh-only step of a caller's job; a batch stamps the revision it finds.
///
/// A supplied `scope` judges named paths without another `build_scope_ignore` and its `git ls-files` pass.
/// `FileWatcher::scope` supplies the watcher's current matcher; the caller must keep it coherent with the effective
/// scan, including any injected watcher settings. No watcher source is propagated into `options` here. `None`
/// builds the matcher from the effective scan. Scope-file changes rebuild the watcher's matcher and request a
/// full rescan, which never reads the supplied `scope`.
///
/// A change set with `full_rescan` does not describe the change fully, so it runs `sync_repo` instead. So does a sync
/// that owns its job (`IndexOptions::job_step` off) over an index that is not complete (`Store::completion`:
/// `IndexCompletion::Incomplete`, a job cut short, or `IndexCompletion::Unrecorded`, no job ever finished): only a
/// whole-tree sync may finish that index as complete (server spec rule 56). The other arguments and the errors are
/// `sync_repo`'s, plus a failed read of the completion. A routed sync is whole-tree, so with `options.git` its git
/// state is a full write; only a named-path sync writes it partially. A named-path sync opens its incomplete mark
/// (`JobMark`, server spec rule 56) after that routing: on its complete index it stays unset until the sync's first
/// row write, and with `job_step` it is never set.
#[allow(clippy::too_many_arguments)] // sync_repo's six plus the change set and the matcher: no natural grouping.
pub fn sync_paths(
    root: &Path,
    store: &Store,
    changes: &ChangeSet,
    options: &IndexOptions,
    scope: Option<&ScopeIgnore>,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, StoreError> {
    let _ = store.heal_segment_vocab_if_empty();
    if changes.full_rescan || (!options.job_step && store.completion()? != IndexCompletion::Complete) {
        return sync_repo(root, store, options, search, progress, cancel);
    }
    let started = Instant::now();
    let scan = options.scan.clone().unwrap_or_default();
    let named: BTreeSet<&String> = changes
        .added
        .iter()
        .chain(&changes.changed)
        .chain(&changes.removed)
        .collect();
    let built;
    let scope = match scope {
        Some(scope) => scope,
        None => {
            built = build_scope_ignore(root, &scan, None);
            &built
        }
    };
    let overrides = Some(&scan.overrides);
    let mut candidates = Vec::with_capacity(named.len());
    for path in &named {
        let (tracked_hash, tracked_stat, never_parsed) = match store.file_by_path(path)? {
            Some(record) => {
                let never_parsed = never_parsed(&record);
                (Some(record.content_hash), Some(SourceStat { size: record.size, modified_at: record.modified_at }), never_parsed)
            }
            None => (None, None, false),
        };
        let in_scope = ScopeVerdict::of(path, root, overrides, scope) == ScopeVerdict::InScope;
        candidates.push(SyncCandidate {
            path: path.to_string(),
            tracked_hash,
            tracked_stat,
            never_parsed,
            in_scope,
        });
    }
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    let mark = JobMark::open(store, indexed_at, options.job_step)?;
    let run = SyncRun {
        root,
        store,
        options,
        indexed_at,
        cancel,
        started,
    };
    let scope = SyncScope {
        candidates,
        files_checked: named.len(),
        scanned: None,
        full: false,
    };
    run_sync(&run, scope, mark, search, progress)
}
