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
//! - `search`: where the builder calls the search sidecar, through the `SearchSink` seam.
//! - `project_index`: shared store/search build, discard and sync operations; callers own lock policy.
//! - `git_state`: the commit the index was brought up to date at and the uncommitted paths it holds.
//! - `engine`: the incremental sync of an index with its tree, whole or by named paths.
//! - `watch_sync`: the live watcher joined to the engine: change sets run syncs, pending files for the stale-result
//!   banners, retry and degrade on contention or failure, re-arm after contention.
//! - `queue`: the index builder's job queue on a QueueKit file: job kinds, SYNC class before cold builds,
//!   coalesced syncs, the catch-up retry, cancel, status, and the jobs a dead builder left.
//! - `builder`: the index builder's logic in process: its messages to and from the server (JSON lines), the held
//!   roots, and the job runner over the queue.
//! - `builder_process`: the index builder as a process (`run_builder`, JSON lines on stdin and stdout, one per state
//!   folder) and the server's client that starts it and keeps it running (`BuilderClient`).

mod builder;
mod builder_process;
mod engine;
mod git;
mod git_state;
mod hooks;
mod index;
mod kit_release;
mod policy;
mod project_index;
mod queue;
mod search;
mod watch_sync;
mod watcher;
mod worktree;

pub use builder::*;
pub use builder_process::*;
pub use engine::*;
#[cfg(test)]
pub(crate) use engine::measurement_test_lock;
pub use git::*;
pub use git_state::*;
pub use hooks::*;
pub use index::*;
pub use kit_release::*;
pub use policy::*;
pub use project_index::*;
pub use queue::*;
pub use search::*;
pub use watch_sync::*;
pub use watcher::*;
pub use worktree::*;
