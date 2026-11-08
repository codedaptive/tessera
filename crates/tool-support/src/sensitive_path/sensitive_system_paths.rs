//! Real spellings of the system roots.

use std::collections::HashSet;
use std::fs;
use std::sync::OnceLock;

use super::fold_path_case::fold_path_case;
use super::sensitive_paths::SENSITIVE_PATHS;

/// Fork src/utils.ts:290-303 reads native system roots once: these directories do not move.
pub(super) fn sensitive_system_paths() -> &'static HashSet<String> {
    static REAL_PATHS: OnceLock<HashSet<String>> = OnceLock::new();
    REAL_PATHS.get_or_init(|| {
        SENSITIVE_PATHS
            .iter()
            // Fork src/utils.ts:294-299 selects only POSIX entries on this platform.
            .filter(|entry| entry.starts_with('/'))
            .filter_map(|entry| fs::canonicalize(entry).ok())
            .map(|real| fold_path_case(&real.to_string_lossy()))
            .collect()
    })
}
