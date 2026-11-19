//! `stamp_module_config_snapshot`: record the module-config files a cold build resolved by.

use std::path::Path;

use ::resolve_base::module_config::{module_config_snapshot, MODULE_CONFIG_METADATA_KEY};
use ::resolve_base::store_context::StoreContext;
use ::store::Store;

/// A successful cold build's module-config stamp (fork `4fdda779`, `src/index.ts`:1020-1025, called at :900): the
/// snapshot of the config files as the project holds them now (`module_config_snapshot`, with no earlier snapshot),
/// under `MODULE_CONFIG_METADATA_KEY`, for a later sync's `module_config_step` to compare against. Advisory like the
/// fork's: a failed write is dropped.
pub(crate) fn stamp_module_config_snapshot(store: &Store, root: &Path, indexed_at: i64) {
    let _ = store.set_metadata(
        MODULE_CONFIG_METADATA_KEY,
        &module_config_snapshot(&StoreContext::new(store, root), None),
        indexed_at,
    );
}
