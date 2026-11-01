//! `JobKind`: what a builder job does (the fork's `JobKind` in `src/extensions/host/builder/queue.ts`).

use serde::{Deserialize, Serialize};

/// The fork's job kinds, by its names (`sync`, `catch-up`, ...), which are also how a kind is written into the
/// queue file. Every kind but `ColdBuild` is in the SYNC class, which always starts before a waiting cold build
/// (`JobKind::is_cold`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobKind {
    /// A full sync of a held root a caller asked for; repeated ones for one root share one waiting job.
    Sync,
    /// The full sync after a root is taken (the changes made while nobody held it, or since its index was
    /// copied); retried with backoff while another writer holds the index.
    CatchUp,
    /// A sync of the paths the file watcher named.
    WatchSync,
    /// A copy of a sibling worktree's index for a root that has none.
    Seed,
    /// The index build of a whole repository: minutes, so it waits behind every SYNC-class job.
    ColdBuild,
    /// The recovery of an index's secondary structures after a writable open found them stale.
    Recover,
    /// The writable open of a root's index (its migrations and repairs).
    Open,
}
