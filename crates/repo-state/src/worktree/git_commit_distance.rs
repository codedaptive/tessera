//! `GitCommitDistance`: commit distance from git's history.

use std::path::PathBuf;

use crate::sync::Git;

/// The fork's `commitDistance` as a `CommitDistance`: `git rev-list --count a...b` (the symmetric difference) run
/// in `dir`'s repository.
pub struct GitCommitDistance<'a> {
    pub git: &'a dyn Git,
    /// A folder in the repository both commits belong to.
    pub dir: PathBuf,
}
