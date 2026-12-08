//! `BuilderService::freshness`: a held root's watcher state now, in the default index folder.

use std::path::Path;

use super::{BuilderFreshness, BuilderService};

impl BuilderService {
    /// `freshness_in` of `root` in the default index folder.
    pub fn freshness(&self, root: &Path) -> Option<BuilderFreshness> {
        self.freshness_in(root, None)
    }
}
