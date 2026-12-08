//! `BuilderClient::release`: let go of a root's default-folder hold.

use super::BuilderClient;

impl BuilderClient {
    /// `release_in` in the default index folder.
    pub fn release(&self, root: &str) {
        self.release_in(root, None)
    }
}
