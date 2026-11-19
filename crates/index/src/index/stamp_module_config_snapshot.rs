//! `stamp_module_config_snapshot`: record the module-config files a cold build resolved by.

use std::path::Path;

use ::resolve_base::module_config::{resolved_module_config_snapshot, MODULE_CONFIG_METADATA_KEY};
use ::resolve_base::store_context::StoreContext;
use ::store::Store;

/// A successful cold build's module-config stamp, written after resolution (fork `4fdda779`, `src/index.ts`:1020-1025,
/// called at :900): `resolved_module_config_snapshot` with the snapshot stored under `MODULE_CONFIG_METADATA_KEY` as
/// the previous one, so the stamp holds the pre-resolution keys, the stored keys, and the nested tsconfig or jsconfig
/// files (with their `extends` chains) the nearest-config walk reads. A later sync's `module_config_step` compares
/// against it. Advisory like the fork's: a failed read of the stored snapshot counts as none, and a failed write is
/// dropped.
pub(crate) fn stamp_module_config_snapshot(store: &Store, root: &Path, indexed_at: i64) {
    let stored = store.metadata(MODULE_CONFIG_METADATA_KEY).ok().flatten();
    let _ = store.set_metadata(
        MODULE_CONFIG_METADATA_KEY,
        &resolved_module_config_snapshot(&StoreContext::new(store, root), stored.as_deref()),
        indexed_at,
    );
}
