//! `remove_dead_staging`: clear the staged copies of seeders that were killed mid-copy.

use std::path::Path;

use host_lock::lockfile::is_process_alive;

use super::is_dead_staging;

/// Remove each file in `dir` that `is_dead_staging` names for this process (the fork's `removeDeadSeedStaging`,
/// seed.ts:360-371). A directory that cannot be listed, or a file gone meanwhile, is left to the next seed.
pub(super) fn remove_dead_staging(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name.to_str().is_some_and(|name| is_dead_staging(name, std::process::id(), &is_process_alive)) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}
