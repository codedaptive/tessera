//! `EnsureOutcome`: what an `ensure` answered (the fork's `EnsureOutcome`, without `seeded`).

use serde::{Deserialize, Serialize};

/// `ready`: the root has its own index, which the builder holds (its writable open was waited for at most the open
/// wait, so it may still be queued, or another live process writes the root); `building`: its cold build is queued
/// or running, here or in another process; `none`: nothing to serve. The fork's `seeded` comes with the
/// worktree-seed feature, and `none`'s `worktree` and `unbuilt` notes with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EnsureOutcome {
    Ready { root: String },
    Building { root: String },
    /// The fork's `{ kind: 'none' }`.
    #[serde(rename = "none")]
    NoIndex {},
}
