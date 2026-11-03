//! `client_key`: one name for a root however it is spelled.

use std::path::Path;

use crate::shared::git::canonical_path;

/// The fork's `canonicalProjectRoot`, as the builder keys its holds (its private `root_key`): the root's real path,
/// as text. The client keys `held`, `building` and `fresh` by it.
pub(super) fn client_key(root: &str) -> String {
    canonical_path(Path::new(root)).to_string_lossy().into_owned()
}
