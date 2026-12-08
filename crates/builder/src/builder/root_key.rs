//! `root_key`: one name for a root however it is spelled.

use std::path::Path;

use ::shared::git::canonical_path;

/// The fork's `canonicalProjectRoot`: the root's real path (made absolute, links followed where it exists), as
/// text. Holds are keyed by it with their folder (`HoldKey`), jobs are queued under it, and replies and pushes name a
/// root by it.
pub(super) fn root_key(root: &Path) -> String {
    canonical_path(root).to_string_lossy().into_owned()
}
