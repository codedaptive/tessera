//! `sync_paths`: bring the index in step with the files one change set names.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::run_sync::run_sync;
use super::sync_candidate::SyncCandidate;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use crate::extract::{build_scope_ignore, is_source_file, ScopeIgnore};
use crate::store::{Store, StoreError};
use crate::sync::{now_ms, sync_repo, ChangeSet, IndexOptions, IndexProgress, SearchSink, SyncResult};

/// The fork's `sync` with scoped paths (the watcher's fast path): the paths `changes` names, added, changed and
/// removed alike (the watcher's lists are hints; disk and the store decide), are reconciled with the same per-path
/// steps as `sync_repo`, without a discovery walk. A path counts as present only when it exists and discovery would
/// keep it (`is_source_file` with `options.scan.overrides`, and the scope matcher), so a path the project has just
/// excluded leaves the index as a whole-tree sync would remove it. A named file whose content hash matches its
/// record costs a read and a hash, nothing more.
///
/// `scope` is the matcher to judge the paths by: the live watcher's own (`FileWatcher::scope`), which it already
/// built from the same settings, so a sync does not pay for another `build_scope_ignore` (one `git ls-files` pass,
/// 50 to 140 ms on this repository). `None` builds it from `options.scan`. The caller that gives one keeps it in
/// step with `options.scan`: the watcher rebuilds its matcher whenever a scope file changes, and that change also
/// asks for a full rescan, which never reads `scope`.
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
    let named: BTreeSet<&String> = changes.added.iter().chain(&changes.changed).chain(&changes.removed).collect();
    let built;
    let scope = match scope {
        Some(scope) => scope,
        None => {
            built = build_scope_ignore(root, &options.scan, None);
            &built
        }
    };
    let overrides = Some(&options.scan.overrides);
    let mut candidates = Vec::with_capacity(named.len());
    for path in &named {
        let tracked_hash = store.file_by_path(path)?.map(|record| record.content_hash);
        let in_scope = is_source_file(path, overrides, Some(root)) && !scope.ignores(path);
        candidates.push(SyncCandidate { path: path.to_string(), tracked_hash, in_scope });
    }
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    let run = SyncRun { root, store, options, indexed_at, cancel, started };
    let scope = SyncScope { candidates, files_checked: named.len(), full: false };
    run_sync(&run, scope, search, progress)
}
