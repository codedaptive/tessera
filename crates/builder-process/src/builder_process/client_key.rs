//! `client_key`: one name for a hold however its root and folder are spelled.

use std::path::Path;

use ::builder::folder_key;
use ::shared::git::canonical_path;

/// The fork's `canonicalProjectRoot` paired with the folder part of the builder's hold key (SPEC rule 39): the
/// root's real path, as text, and `folder_key` of `folder` there (None for the default folder, however it is named).
/// The client keys `held`, `building` and `fresh` by it, as the builder keys its holds.
pub(super) fn client_key(root: &str, folder: Option<&str>) -> (String, Option<String>) {
    let root = canonical_path(Path::new(root));
    let folder = folder_key(&root, folder);
    (root.to_string_lossy().into_owned(), folder)
}
