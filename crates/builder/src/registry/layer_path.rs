//! One root's layer record file.

use super::record_path;
use std::path::{Path, PathBuf};

/// `<state dir>/project-layers/<the file name of the root's record>`. Outside `projects/`, so neither
/// `list_registered_projects` (which reads every `.json` there) nor the fork reads a layer record as a project
/// record.
pub fn layer_path(state_dir: &Path, canonical_root: &str) -> PathBuf {
    let record = record_path(state_dir, canonical_root);
    let mut path = state_dir.join("project-layers");
    path.extend(record.file_name());
    path
}
