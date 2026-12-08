//! `register_root`: the `register` request, registering a root over a base while this builder may hold it.
//! It needs the zone's real builder, registry and index, so it has no sibling test: proved by
//! zit_register_over_a_held_seeded_root_drops_its_index_and_builds_the_overlay,
//! zit_a_refused_register_comes_back_with_the_registry_reason (missing_base, another_kind, another_base) and
//! zit_an_index_layer_over_a_seeded_copy_cold_builds_and_answers in
//! crates/tessera/tests/sync/builder_register_request.rs.

use std::path::Path;

use super::close_held_root::close_held_root;
use super::rehold_root::rehold_root;
use super::service_shared::ServiceShared;
use crate::folder::{folder_key, index_folder};
use crate::registry::{
    layer_path, register_project_over_with, registered_project_of, ProjectKind, RegisterOptions, RegisteredProject,
};
use crate::seed::{discard_index_files, discard_replaced_index};
use ::shared::git::{canonical_path, default_vcs, git_common_dir};
use ::store::location::database_path_in;
use ::watch_sync::WatchSyncError;

/// Registers `root` over `base` as a `kind` layer (`register_project_over_with`, the base checked) and returns the
/// record written. The record is the root's whatever the folder (it serves every folder); the index it may drop,
/// close and hold again is the one in `folder` (None: the default folder), its base's in the same folder (SPEC rule
/// 39). The common dir is the one already recorded, else the root's git common dir. When the root has an
/// index and no layer file yet, so the registration may drop that index, the index is first closed in this builder
/// with `writer.pid` and `rebuild.pid` kept this process's (`close_held_root`), dropped without taking a lock
/// (`discard_index_files`), and the root opened again afterwards (`rehold_root`) whatever the registration answered:
/// an overlay's open builds it, an index layer's dropped index is cold-built. Otherwise a replaced index is dropped
/// with `discard_replaced_index`, which refuses while this process holds the root's locks. Fails with `Failed`
/// carrying the registry's reason unchanged, or "the index of <root> is in use" when the root could not be closed.
pub(super) fn register_root(
    shared: &ServiceShared,
    root: &str,
    base: &str,
    kind: ProjectKind,
    folder: Option<&str>,
) -> Result<RegisteredProject, WatchSyncError> {
    let state_dir = &shared.options.state_dir;
    let root = canonical_path(Path::new(root));
    let folder = folder_key(&root, folder);
    let folder = folder.as_deref();
    let common_dir = registered_project_of(state_dir, &root)
        .and_then(|rec| rec.common_dir)
        .or_else(|| git_common_dir(&root).map(|dir| dir.to_string_lossy().into_owned()));
    let opts = RegisterOptions { kind: Some(kind), base: Some(base.into()), common_dir, ..Default::default() };
    let may_drop = database_path_in(&root, index_folder(folder).as_deref()).is_file()
        && matches!(layer_path(state_dir, &root.to_string_lossy()).try_exists(), Ok(false));
    if may_drop {
        close_held_root(shared, &root, folder).map_err(WatchSyncError::Failed)?;
    }
    let discard: &dyn Fn(&Path) -> std::io::Result<()> =
        if may_drop { &|root| discard_index_files(root, folder) } else { &|root| discard_replaced_index(root, folder) };
    let registered = register_project_over_with(state_dir, &root, &opts, &default_vcs(), discard);
    if may_drop {
        rehold_root(shared, &root, folder);
    }
    registered.map_err(|e| WatchSyncError::Failed(e.to_string()))
}
