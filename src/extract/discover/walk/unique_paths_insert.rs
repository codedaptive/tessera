//! `UniquePaths::insert`: add a path once.

use crate::extract::discover::UniquePaths;

impl UniquePaths {
    /// Adds `path` at the end unless it is already there.
    pub(in crate::extract::discover) fn insert(&mut self, path: String) {
        if self.seen.insert(path.clone()) {
            self.order.push(path);
        }
    }
}
