//! `nearest_index_root`: plain index discovery for the shared call selector.

use std::path::{Path, PathBuf};

use crate::shared::git::canonical_path;
use crate::store::location::database_path;

/// The fork's `findNearestCodeGraphRoot`: the nearest directory at or above `path` (absolute) holding an index
/// file (`database_path`), canonical; `None` when no directory up to the file-system root does.
///
/// The shared server `select_index_root_for_call` adds repository and builder rules on top of this plain walk.
/// Both the server's ensure gate and the tool adapters use that selector to agree on the index they answer from.
pub fn nearest_index_root(path: &Path) -> Option<PathBuf> {
    path.ancestors()
        .find(|dir| database_path(dir).is_file())
        .map(canonical_path)
}
