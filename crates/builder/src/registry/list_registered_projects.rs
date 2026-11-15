//! Listing every registered root (fork 4fdda779 project-registry.ts:291-305).

use super::{registry_dir, valid_records_by_root::valid_records_by_root, RegisteredProject};
use std::path::Path;

/// Every valid record in the registry, sorted by root. A registry that cannot be read lists nothing. Each `.json`
/// file is read and checked by `parse_record` against the root it names, so a file that cannot be read or fails
/// those checks is skipped. Taken without the record lock: a record is only ever replaced whole, by a rename.
pub fn list_registered_projects(state_dir: &Path) -> Vec<RegisteredProject> {
    let Ok(entries) = std::fs::read_dir(registry_dir(state_dir)) else {
        return Vec::new();
    };
    valid_records_by_root(
        entries
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".json"))
            .filter_map(|entry| std::fs::read_to_string(entry.path()).ok()),
    )
}
