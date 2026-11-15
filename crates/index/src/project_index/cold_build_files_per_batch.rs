//! `COLD_BUILD_FILES_PER_BATCH`: the transaction size of a cold build through `build_project_index`.

/// File bundles per store transaction in a cold build through `build_project_index` when the caller leaves
/// `files_per_batch` at 0: the store's advised bound for a bulk load (`docs/lanes/store.md`, "Bulk load": 166 s
/// down to 40 s at 200k nodes). Syncs keep one file per transaction, so a reader never waits long behind an edit.
pub const COLD_BUILD_FILES_PER_BATCH: usize = 200;
