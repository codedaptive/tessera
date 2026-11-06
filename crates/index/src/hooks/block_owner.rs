//! `BlockOwner`: which hook blocks belong to the project being installed, removed or checked.

use std::cell::OnceCell;
use std::path::Path;

use ::repo_state::Git;

/// The fork's `ownerFor`: the block naming the project's root, and, for the work tree's top-level project only, a
/// block from an older install (which named no root, so it synced from the folder git runs hooks in). The toplevel
/// is asked of git once, and only when such a block is met.
pub(super) struct BlockOwner<'a> {
    pub(super) git: &'a dyn Git,
    pub(super) project_root: &'a Path,
    /// The project's `root_key`.
    pub(super) root: String,
    /// The work tree's top level as a `root_key`, once asked.
    pub(super) toplevel: OnceCell<Option<String>>,
}
