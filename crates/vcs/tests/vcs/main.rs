//! Integration tests of the git spawn: each runs a real process (rule 11). `git_output` against a real
//! repository; `read_child_activity` on live and dead processes; `wait_bounded` on a spinning child and a
//! sleeping one. It also holds shared's git helpers (`git_common_dir`, `git_worktree_root`) against real
//! repositories.

mod git_output;
mod read_child_activity;
mod shared_git_common_dir;
mod shared_git_worktree_root;
mod wait_bounded;
