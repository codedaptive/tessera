//! `BuilderService::freshness_in`: the watcher state now of a root's hold in one index folder.

use std::path::Path;

use super::freshness_of::freshness_of;
use super::hold_key::HoldKey;
use super::{BuilderFreshness, BuilderService};

impl BuilderService {
    /// The watcher state of the hold of `root` (any spelling of it) in the index folder `folder` (None: the default
    /// folder), as a `freshness` push would carry it; `None` when that index is not held or its release has begun. A
    /// hold of the root in another folder is another hold (SPEC rule 39).
    pub fn freshness_in(&self, root: &Path, folder: Option<&str>) -> Option<BuilderFreshness> {
        let key = HoldKey::of(root, folder);
        let state = self.shared.lock();
        state.holds.get(&key).filter(|hold| !hold.closed).map(|hold| freshness_of(&key.root, hold))
    }
}
