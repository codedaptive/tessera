//! `sync_paths`: bring the index in step with the files one change set names.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::run_sync::run_sync;
use super::sync_candidate::SyncCandidate;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use crate::extract::{build_scope_ignore, is_source_file, ScopeIgnore, SourceStat};
use crate::store::{Store, StoreError};
use crate::sync::{now_ms, sync_repo, ChangeSet, IndexOptions, IndexProgress, SearchSink, SyncResult};

/// The fork's `sync` with scoped paths (the watcher's fast path): the paths `changes` names, added, changed and
/// removed alike (the watcher's lists are hints; disk and the store decide), are reconciled with the same per-path
/// steps as `sync_repo`, without a discovery walk. A path counts as present only when it exists and discovery would
/// keep it (the effective scan's overrides and the scope matcher), so a path the project has just excluded leaves
/// the index as a whole-tree sync would remove it. A regular file whose size and nonzero whole-ms mtime match its
/// record skips reading; otherwise a matching hash refreshes a changed stat. Named-path sync never heals zero-node
/// rows. An absent scan uses zero-config settings here, never a config file load.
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
        let (tracked_hash, tracked_stat) = match store.file_by_path(path)? {
            Some(record) => (Some(record.content_hash), Some(SourceStat { size: record.size, modified_at: record.modified_at })),
            None => (None, None),
        };
        let in_scope = is_source_file(path, overrides, Some(root)) && !scope.ignores(path);
        candidates.push(SyncCandidate {
            path: path.to_string(),
            tracked_hash,
            tracked_stat,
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
