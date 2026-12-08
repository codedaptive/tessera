//! `BuilderClient::ensure`: make the index that answers a path ready, in the default folder.

use super::BuilderClient;
use ::builder::EnsureOutcome;

impl BuilderClient {
    /// `ensure_in` in the default index folder.
    pub fn ensure(&self, project_path: &str, anchor_root: Option<&str>) -> EnsureOutcome {
        self.ensure_in(project_path, anchor_root, None)
    }
}
