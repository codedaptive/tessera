//! `BuilderService::freshness`: a held root's watcher state now.

use std::path::Path;

use super::freshness_of::freshness_of;
use super::root_key::root_key;
use super::{BuilderFreshness, BuilderService};

impl BuilderService {
    /// The watcher state of the held `root` (any spelling of it), as a `freshness` push would carry it; `None` when
    /// it is not held or its release has begun.
    pub fn freshness(&self, root: &Path) -> Option<BuilderFreshness> {
        let key = root_key(root);
        let state = self.shared.lock();
        state.holds.get(&key).filter(|hold| !hold.closed).map(|hold| freshness_of(&key, hold))
    }
}
