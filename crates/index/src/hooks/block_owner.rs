//! `BlockOwner`: which hook blocks belong to the project being installed, removed or checked.

use std::cell::OnceCell;
use std::path::Path;

use ::repo_state::Vcs;

/// The fork's `ownerFor`: the block naming the project's root, and, for the working copy's top-level project only,
/// a block from an older install (which named no root, so it synced from the folder git runs hooks in). The
/// working-copy root is asked of `vcs` once, and only when such a block is met.
pub(super) struct BlockOwner<'a> {
    pub(super) vcs: &'a dyn Vcs,
    pub(super) project_root: &'a Path,
    /// The project's `root_key`.
    pub(super) root: String,
    /// The working copy's root as a `root_key`, once asked.
    pub(super) toplevel: OnceCell<Option<String>>,
}
