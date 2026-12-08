//! `is_scope_file`: the files whose edit changes the index's scope.

use super::is_in_data_folder::is_in_data_folder;

/// True for a root-relative, `/`-separated path naming a file the index's scope is built from: `.git/info/exclude`,
/// the root `codegraph.json`, the root `.gitignore` and any nested `<dir>/.gitignore`. False for any path inside a
/// CodeGraph data folder for the index kept in `folder` (`is_in_data_folder`; `.codegraph/.gitignore` included): the
/// data folder is in no index's tree. Otherwise by name only: unlike `EventFilter::classify`, a nested `.gitignore`
/// under an ignored folder counts too, since a whole-tree reconcile it triggers is always right, only slower.
pub fn is_scope_file(rel: &str, folder: &str) -> bool {
    !is_in_data_folder(rel, folder)
        && (matches!(rel, ".git/info/exclude" | "codegraph.json" | ".gitignore") || rel.ends_with("/.gitignore"))
}
