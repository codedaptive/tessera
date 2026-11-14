//! `count_pending`: the files the index has not caught up with (fork 4fdda779 cli.ts:194-205, readCheckpoint's
//! pending count; S-130).

use ::repo_state::count_changes_since_index;
use ::source_files::load_scan_config;
use ::store::Store;
use std::path::Path;

/// Added + modified + removed, counted inline on `store`'s connection with no deadline; `None` only when the count
/// fails.
pub(crate) fn count_pending(root: &Path, store: &Store) -> Option<usize> {
    count_changes_since_index(root, store, &load_scan_config(root))
        .ok()
        .map(|counts| counts.added + counts.modified + counts.removed)
}
