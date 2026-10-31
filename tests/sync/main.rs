//! Integration tests for `tessera::sync` over real temp folders: the live watcher on the OS's own file events
//! (create, modify, delete, a coalesced burst, ignored paths, the git-operation hold, a new folder), and the git
//! hooks and worktree helpers against real git repositories.

mod support;
mod watcher_live;
mod git_hooks_real;
mod worktree_real;
