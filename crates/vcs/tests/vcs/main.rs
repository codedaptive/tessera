//! Integration tests of the git spawn: each runs a real process (rule 11). `git_output` against a real
//! repository; `read_child_activity` on live and dead processes; `wait_bounded` on a spinning child and a
//! sleeping one. It also holds shared's git helpers (`git_common_dir`, `git_worktree_root`) against real
//! repositories, and `GitVcs` against real git in temp repositories: every `Vcs` question (`content_ids` fed through
//! stdin) plus `hooks_dir` and `release_tags` (`git_vcs_*`, with `git_fixture`).

mod git_fixture;
mod git_output;
mod git_vcs_changes;
mod git_vcs_content_ids;
mod git_vcs_file_at_revision;
mod git_vcs_history;
mod git_vcs_listing;
mod git_vcs_release_tags;
mod git_vcs_skip_worktree;
mod git_vcs_uncommitted_paths;
mod git_vcs_worktrees;
mod read_child_activity;
mod shared_git_common_dir;
mod shared_git_worktree_root;
mod wait_bounded;
