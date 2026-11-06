//! `BlockOwner::new`: the owner test for one project root.

use std::cell::OnceCell;
use std::path::Path;

use super::block_owner::BlockOwner;
use super::root_key::root_key;
use ::repo_state::Git;

impl<'a> BlockOwner<'a> {
    /// Keys the project by its `root_key`; git is not asked anything until an older block needs the toplevel.
    pub(super) fn new(git: &'a dyn Git, project_root: &'a Path) -> Self {
        BlockOwner { git, project_root, root: root_key(project_root), toplevel: OnceCell::new() }
    }
}
