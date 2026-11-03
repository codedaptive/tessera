//! `EnsureOutcome`: what an `ensure` answered (the fork's `EnsureOutcome`, without `seeded`).

use serde::{Deserialize, Serialize};

use super::UnbuiltDirectory;

/// `ready`: the root has its own index, which the builder holds (its writable open was waited for at most the open
/// wait, so it may still be queued, or another live process writes the root); `building`: its cold build is queued
/// or running, here or in another process; `none`: nothing to serve, with optional notes for the caller. The fork's
/// `seeded` and population of `worktree` come with the worktree-seed feature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EnsureOutcome {
    Ready { root: String },
    Building { root: String },
    /// The fork's `{ kind: 'none', worktree?, unbuilt? }`; absent notes are omitted on the wire.
    #[serde(rename = "none")]
    NoIndex {
        /// A git worktree a later call may still give an index. Not populated until worktree-seed.
        #[serde(skip_serializing_if = "Option::is_none")]
        worktree: Option<String>,
        /// A directory whose build failed, or whose root was refused when an admission policy supplies a reason.
        #[serde(skip_serializing_if = "Option::is_none")]
        unbuilt: Option<UnbuiltDirectory>,
    },
}
