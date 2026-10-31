//! Integration tests for `tessera::sync` over real temp folders: the live watcher on the OS's own file events
//! (create, modify, delete, a coalesced burst, ignored paths, the git-operation hold, a new folder), the git
//! hooks and worktree helpers against real git repositories, and the cold build of a repository into a store
//! (a multi-language repository read back, determinism, and the measurement of `src/`, run by hand).

mod git_hooks_real;
mod index_determinism;
mod index_measurement;
mod index_pipeline;
mod support;
mod watcher_live;
mod worktree_real;
