//! Repository change measurements, git operations and worktree discovery.

pub mod engine;
pub mod git;
mod worktree;
pub use engine::*;
#[cfg(any(test, feature = "test-support"))]
pub use engine::measurement_test_lock;
pub use git::*;
pub use worktree::*;
