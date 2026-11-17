//! `disk_entry_exists`: the disk half of the fork's resolver `fileExists` (src/resolution/index.ts:1031-1040).

use std::path::Path;

use super::lexical_path_within_root::lexical_path_within_root;

/// Whether `path` names a file or a directory under `root`. A path that leaves the root lexically is never one
/// (#1631); symlinks are not resolved, so an in-root link to an outside entry counts (#935); a directory counts
/// because the fork probes with `existsSync` (index.ts:1037-1040), not a file-only stat.
pub(super) fn disk_entry_exists(root: &Path, path: &str) -> bool {
    lexical_path_within_root(root, path).is_some_and(|p| p.exists())
}
