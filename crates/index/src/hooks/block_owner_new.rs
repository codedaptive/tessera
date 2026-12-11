//! `BlockOwner::new`: the owner test for one project root.

use std::cell::OnceCell;
use std::path::Path;

use super::block_owner::BlockOwner;
use super::root_key::root_key;
use ::repo_state::Vcs;

impl<'a> BlockOwner<'a> {
    /// Keys the project by its `root_key`; `vcs` is not asked anything until a rootless block needs the toplevel.
    pub(super) fn new(vcs: &'a dyn Vcs, project_root: &'a Path) -> Self {
        BlockOwner { vcs, project_root, root: root_key(project_root), toplevel: OnceCell::new() }
    }
}
