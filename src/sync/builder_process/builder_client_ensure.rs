//! `BuilderClient::ensure`: make the index that answers a path ready.

use super::ensure_with::ensure_with;
use super::BuilderClient;
use crate::sync::EnsureOutcome;

impl BuilderClient {
    /// The fork's `ensure`: the builder holds the indexed root that answers `project_path` (`ready`), or queues its
    /// cold build (`building`), or has nothing to serve (`none`). `anchor_root` is the calling session's anchor root,
    /// for a call that has one. Never fails: a builder that is down past the up wait, exits, or does not answer within
    /// the ensure timeout answers `none`. The answer is remembered, so a restarted builder is asked for the same.
    pub fn ensure(&self, project_path: &str, anchor_root: Option<&str>) -> EnsureOutcome {
        ensure_with(&self.shared, project_path, anchor_root)
    }
}
