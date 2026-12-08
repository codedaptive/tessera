//! `BuilderClient::caught_up`: wait for a held root's first catch-up, in the default folder.

use super::BuilderClient;

impl BuilderClient {
    /// `caught_up_in` in the default index folder.
    pub fn caught_up(&self, root: &str) {
        self.caught_up_in(root, None)
    }
}
