//! `BlockOwner::owns`: whether one hook block is the project's.

use std::path::Path;

use super::block_owner::BlockOwner;
use super::root_key::root_key;

impl BlockOwner<'_> {
    /// Whether a block naming `block_root` (`None` for an older block) is this project's.
    pub(super) fn owns(&self, block_root: Option<&str>) -> bool {
        match block_root {
            Some(root) => root == self.root,
            None => {
                let toplevel = self.toplevel.get_or_init(|| {
                    let answer = self.git.run(self.project_root, &["rev-parse", "--show-toplevel"]);
                    answer.stdout().map(|out| root_key(Path::new(out)))
                });
                toplevel.as_deref() == Some(self.root.as_str())
            }
        }
    }
}
