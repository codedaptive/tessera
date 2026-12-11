//! `BlockOwner::owns`: whether one hook block is the project's.

use super::block_owner::BlockOwner;
use super::root_key::root_key;

impl BlockOwner<'_> {
    /// Whether a block naming `block_root` (`None` for a block that names no root) is this project's.
    pub(super) fn owns(&self, block_root: Option<&str>) -> bool {
        match block_root {
            Some(root) => root == self.root,
            None => {
                let toplevel = self
                    .toplevel
                    .get_or_init(|| self.vcs.working_copy_root(self.project_root).ok().map(|top| root_key(&top)));
                toplevel.as_deref() == Some(self.root.as_str())
            }
        }
    }
}
