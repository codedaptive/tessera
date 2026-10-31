//! Sync: keeping an index in step with its worktree, from the fork's `src/sync/`. Owned by the sync lane.
//!
//! - `git`: the `Git` seam every git call here goes through, and its real implementation.
//! - `worktree`: working-tree roots, common dirs, borrowed indexes, nested repositories, a repository's worktrees,
//!   and the nearest indexed sibling to copy an index from.
//! - `hooks`: the git hooks that refresh the index when the live watcher is off.
//! - `policy`: whether the live watcher runs for a project, and its debounce override.
//! - `watcher`: the live file watcher, which hands coalesced change sets to the sync engine.
//! - `index`: the cold build of a repository root into the store: discovery, extraction on a bounded pool of
//!   threads, writes, resolution.

mod git;
mod hooks;
mod index;
mod policy;
mod watcher;
mod worktree;

pub use git::*;
pub use hooks::*;
pub use index::*;
pub use policy::*;
pub use watcher::*;
pub use worktree::*;
