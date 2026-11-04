//! Init's explanation when the owner selects a different data-directory name.

use crate::store::location::DEFAULT_CODEGRAPH_DIR;
use std::path::Path;

/// Formats the fork's WSL notice from owner-selected and configured names, without choosing either name.
pub(super) fn init_data_dir_notice(selected: &Path, configured: &str) -> Option<String> {
    let name = selected.file_name()?.to_string_lossy();
    (name != configured).then(|| format!(
        "The index is in {name}/: this project is on a Windows drive, so WSL keeps its own index \
         rather than share {DEFAULT_CODEGRAPH_DIR}/ with CodeGraph on Windows. Set CODEGRAPH_DIR to choose the name yourself."
    ))
}
