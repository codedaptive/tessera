//! `remove_index_root`: the `removeIndex` request, the user's explicit removal of a root's index (`uninit`).
//! It needs the zone's real builder and index, so it has no sibling test: proved by
//! zit_remove_index_under_a_held_root_releases_it_and_removes_the_index in
//! crates/tessera/tests/sync/builder_index_requests.rs.

use std::io;
use std::path::Path;

use super::hold_key::HoldKey;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;
use crate::folder::index_folder;
use crate::registry::{registered_project_of, settle_project_if_unchanged, RecordSettlement, SettleOutcome};
use ::shared::git::canonical_path;
use ::store::location::{code_graph_dir_in, remove_directory_in};
use ::watch_sync::WatchSyncError;

/// Lets go of `root`'s (canonical) index in `folder` (None: the default folder) and deletes that data folder,
/// answering whether there was one; the root's indexes in other folders, and their holds, are left as they are, and
/// so is its registry record for a named folder (`remove_named`). The user asked, so
/// there is no liveness judgement (unlike `registry::tear_down_root`, which keeps a live root). A root whose build is
/// under way here (`building`) is `LockUnavailable`; else its key is put in `building` for the removal, so no
/// `ensure` holds it meanwhile, and taken out at the end whatever happens. The hold is released with `writer.pid`
/// freed (`release_hold`); an index still open elsewhere is logged and the removal goes on. In the default folder, a registered root's
/// folder is deleted under its record lock and its record removed with it (`settle_project_if_unchanged`), as the
/// teardown does; a record changed meanwhile is kept and the folder deleted anyway. An error is `Failed`
/// ("could not remove the index of <root>: <error>").
pub(super) fn remove_index_root(shared: &ServiceShared, root: &str, folder: Option<&str>) -> Result<bool, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    let name = &key.root;
    {
        let mut state = shared.lock();
        if state.building.contains(&key) {
            return Err(WatchSyncError::LockUnavailable(format!("a build of {name} is under way")));
        }
        state.building.insert(key.clone());
    }
    shared.notify();
    if !release_hold(shared, &key, true) {
        shared.log(&format!("the index of {name} is still open elsewhere; removing it anyway"));
    }
    let removed = match key.folder.as_deref() {
        None => remove(&shared.options.state_dir, &root, index_folder(None).as_deref()),
        Some(name) => remove_named(&root, name),
    };
    shared.lock().building.remove(&key);
    shared.notify();
    removed.map_err(|e| WatchSyncError::Failed(format!("could not remove the index of {name}: {e}")))
}

/// Deletes the data folder `data_folder` of `root`, and its record under the record lock when it is registered;
/// whether the folder (or an entry in its place) was there.
fn remove(state_dir: &Path, root: &Path, data_folder: Option<&str>) -> io::Result<bool> {
    let existed = std::fs::symlink_metadata(code_graph_dir_in(root, data_folder)).is_ok();
    let settled = match registered_project_of(state_dir, root) {
        Some(rec) => settle_project_if_unchanged(state_dir, &rec, || {
            remove_directory_in(root, data_folder)?;
            Ok(RecordSettlement::Remove)
        })?,
        None => SettleOutcome::Gone,
    };
    if settled != SettleOutcome::Removed {
        remove_directory_in(root, data_folder)?;
    }
    Ok(existed)
}

/// Deletes the named data folder `name` of `root` alone; whether it (or an entry in its place) was there. The root's
/// registry record is kept: it serves every folder of the root, so the default folder's registration (and its layer)
/// outlives a named folder's removal.
fn remove_named(root: &Path, name: &str) -> io::Result<bool> {
    let existed = std::fs::symlink_metadata(code_graph_dir_in(root, Some(name))).is_ok();
    remove_directory_in(root, Some(name))?;
    Ok(existed)
}
