//! `EnsureOutcome`: what an `ensure` answered (the fork's `EnsureOutcome`, its `seeded` answered as `ready`).

use serde::{Deserialize, Serialize};

use super::UnbuiltDirectory;

/// `ready`: the root has its own index, which the builder holds (its writable open was waited for at most the open
/// wait, so it may still be queued, or another live process writes the root); `building`: its cold build is queued
/// or running, here or in another process; `none`: nothing to serve, with optional notes for the caller. `ready` also
/// answers a worktree just seeded from a sibling worktree and now held: there is no `seeded` kind (the fork's
/// server reads `seeded` as `ready`, client.ts:471). `building` also answers a seed still queued or running.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EnsureOutcome {
    Ready { root: String },
    Building { root: String },
    /// The fork's `{ kind: 'none', worktree?, unbuilt? }`; absent notes are omitted on the wire.
    #[serde(rename = "none")]
    NoIndex {
        /// A git worktree a later call may still give an index: set when its seed from a sibling worktree failed, or
        /// when its cold build failed or the admission refused it and the worktree had no abandoned index.
        #[serde(skip_serializing_if = "Option::is_none")]
        worktree: Option<String>,
        /// A directory whose build failed, or whose root was refused when an admission policy gives a reason; not a
        /// plain root now inside git (a bare `none`).
        #[serde(skip_serializing_if = "Option::is_none")]
        unbuilt: Option<UnbuiltDirectory>,
    },
}
