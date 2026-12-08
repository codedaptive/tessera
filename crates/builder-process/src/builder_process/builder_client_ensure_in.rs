//! `BuilderClient::ensure_in`: make the index in a folder that answers a path ready.

use super::build_ask::BuildAsk;
use super::ensure_with::ensure_with;
use super::BuilderClient;
use ::builder::EnsureOutcome;

impl BuilderClient {
    /// The fork's `ensure`, in the index folder `folder` (None: the default folder; SPEC rule 39): the builder holds
    /// the indexed root that answers `project_path` in that folder (`ready`), or queues its cold build (`building`),
    /// or has nothing to serve (`none`). `anchor_root` is the calling session's anchor root, for a call that has one.
    /// Never fails: a builder that is down past the up wait, exits, or does not answer within the ensure timeout
    /// answers `none`. The answer is remembered under the root and folder, so a restarted builder is asked for the
    /// same.
    pub fn ensure_in(&self, project_path: &str, anchor_root: Option<&str>, folder: Option<&str>) -> EnsureOutcome {
        let ask = BuildAsk {
            project_path: project_path.to_string(),
            anchor_root: anchor_root.map(str::to_string),
            folder: folder.map(str::to_string),
        };
        ensure_with(&self.shared, ask)
    }
}
