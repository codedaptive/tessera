//! `is_always_ignored`: paths the watcher drops whatever the ignore rules say.

use crate::extract::is_codegraph_data_dir;

/// Inside `.git/` or a CodeGraph data folder (extract's `is_codegraph_data_dir`: the active one and a sibling such
/// as `.codegraph-win` another environment made in the same tree, so neither watches the other's index writes), at
/// any depth.
pub(super) fn is_always_ignored(rel: &str) -> bool {
    rel.split('/').any(|part| part == ".git" || is_codegraph_data_dir(part))
}
