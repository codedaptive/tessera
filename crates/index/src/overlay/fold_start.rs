//! `fold_start`: choose the paths a fold syncs and mark the fold under way before its first row.
//!
//! Proven by the ZITs `zit_fold_in_updates_only_the_landed_files` and
//! `zit_fold_interrupted_after_its_first_row_claims_no_revision_and_folds_again`
//! (crates/tessera/tests/sync/overlay_engine.rs).

use std::collections::BTreeSet;
use std::path::Path;

use super::fold_plan::FoldPlan;
use super::overlay_error::OverlayError;
use super::FOLD_IN_KEY;
use crate::{indexed_dirty_paths, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::{Revision, Vcs};
use ::store::{Store, StoreBatch};
use ::watcher::ChangeSet;

/// The fold's plan, or `None` when no fold is under way, the base's commit is the revision checked out at `root`, and
/// no path is dirty now or held as uncommitted by the base (nothing is written then). The fold starts from the mark's
/// old commit when `FOLD_IN_KEY` holds one (an unfinished fold), else from `INDEXED_AT_COMMIT_KEY`; neither, or a mark
/// that does not read back, is `OverlayError::NoRevision`. The paths are those `changed_between` that commit and HEAD,
/// the mark's paths, the uncommitted paths the index held at that commit (`indexed_dirty_paths`; without a mark only,
/// since the mark's paths already hold them, and an untrusted set is `NoRevision`), and the paths dirty now.
///
/// Before returning it writes, in one transaction, the mark (old commit and paths) and empty commit and dirty-set
/// keys: before the first row the base stops claiming its old revision, and a fold that stops before its stamp is
/// folded again over the same paths. The mark keeps the old commit and names exactly the paths to fold, so the next
/// run needs no whole-tree reconcile. `updated_at` stamps the metadata.
pub(super) fn fold_start(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    updated_at: i64,
) -> Result<Option<FoldPlan>, OverlayError> {
    let mark = read_mark(store)?;
    let from = match &mark {
        Some((from, _)) => from.clone(),
        None => store
            .metadata(INDEXED_AT_COMMIT_KEY)
            .map_err(OverlayError::Store)?
            .filter(|commit| !commit.is_empty())
            .ok_or(OverlayError::NoRevision)?,
    };
    let head = vcs.revision(root).map_err(OverlayError::Vcs)?;
    let dirty = vcs.dirty_paths(root).map_err(OverlayError::Vcs)?;
    let held = match mark {
        Some((_, paths)) => paths,
        None => {
            let held = indexed_dirty_paths(store, &from)
                .map_err(OverlayError::Store)?
                .ok_or(OverlayError::NoRevision)?;
            if from == head.0 && held.is_empty() && dirty.is_empty() {
                return Ok(None);
            }
            held
        }
    };
    let committed = vcs.changed_between(root, &Revision(from.clone()), &head).map_err(OverlayError::Vcs)?;
    let paths: Vec<String> = committed
        .into_iter()
        .map(|change| change.path)
        .chain(held)
        .chain(dirty.iter().cloned())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let mark = serde_json::json!({ "from": from, "paths": paths }).to_string();
    store
        .write_batch_with_metadata(
            &StoreBatch::default(),
            &[(FOLD_IN_KEY, mark.as_str()), (INDEXED_AT_COMMIT_KEY, ""), (INDEXED_DIRTY_PATHS_KEY, "")],
            updated_at,
        )
        .map_err(OverlayError::Store)?;
    let changes = ChangeSet { added: Vec::new(), changed: paths, removed: Vec::new(), full_rescan: false };
    Ok(Some(FoldPlan { head, changes, dirty }))
}

/// The fold under way as (old commit, paths); `None` when `FOLD_IN_KEY` is empty or absent. A mark that is not the
/// `{"from", "paths"}` object, or whose commit is empty, is `NoRevision`: the caller's whole-tree sync is always right.
fn read_mark(store: &Store) -> Result<Option<(String, Vec<String>)>, OverlayError> {
    let text = store.metadata(FOLD_IN_KEY).map_err(OverlayError::Store)?.unwrap_or_default();
    if text.is_empty() {
        return Ok(None);
    }
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|_| OverlayError::NoRevision)?;
    let from = value.get("from").and_then(|from| from.as_str()).filter(|from| !from.is_empty());
    let paths = value
        .get("paths")
        .and_then(|paths| paths.as_array())
        .and_then(|list| list.iter().map(|path| path.as_str().map(String::from)).collect::<Option<Vec<_>>>());
    match (from, paths) {
        (Some(from), Some(paths)) => Ok(Some((from.to_string(), paths))),
        _ => Err(OverlayError::NoRevision),
    }
}
