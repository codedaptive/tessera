//! `git_nested_repositories`: the gitlinks a folder's index records.

use super::parse_staged_entries::parse_staged_entries;
use super::staged_listing::staged_listing;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// The gitlink paths of `staged_listing` in `dir`, in listing order: the only part of the staged listing
/// crates/source-files/src/discover/git/discover_embedded_repo_roots.rs:45-55 uses.
pub(crate) fn git_nested_repositories(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<String>, VcsError> {
    let listing = staged_listing(policy, dir)?;
    Ok(parse_staged_entries(&listing).into_iter().filter(|(_, is_gitlink)| *is_gitlink).map(|(path, _)| path).collect())
}
