//! `sync_paths`: bring the index in step with the files one change set names.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::never_parsed::never_parsed;
use super::run_sync::run_sync;
use ::repo_state::engine::sync_candidate::SyncCandidate;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use ::source_files::build_scope_ignore;
use ::source_files::is_source_file;
use ::source_files::ScopeIgnore;
use ::source_files::SourceStat;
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
/// shortcuts and are re-extracted even when their bytes match. Named-path sync never heals wiped zero-node rows.
/// An absent scan uses zero-config settings here, never a config file load.
///
/// A supplied `scope` judges named paths without another `build_scope_ignore` and its `git ls-files` pass.
/// `FileWatcher::scope` supplies the watcher's current matcher; the caller must keep it coherent with the effective
/// scan, including any injected watcher settings. No watcher source is propagated into `options` here. `None`
/// builds the matcher from the effective scan. Scope-file changes rebuild the watcher's matcher and request a
/// full rescan, which never reads the supplied `scope`.
///
/// A change set with `full_rescan` does not describe the change fully, so it runs `sync_repo` instead. The other
/// arguments and the errors are `sync_repo`'s; the git state, with `options.git`, is recorded as a partial write.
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
    if changes.full_rescan {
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
        let in_scope = is_source_file(path, overrides, Some(root)) && !scope.ignores(path);
        candidates.push(SyncCandidate {
            path: path.to_string(),
            tracked_hash,
            tracked_stat,
            never_parsed,
            in_scope,
        });
    }
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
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
    run_sync(&run, scope, search, progress)
}
