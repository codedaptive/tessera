//! Worktree awareness, the fork's `src/sync/worktree.ts` and the listing half of its worktree-lifecycle `git.ts`:
//! a folder's working-tree root and git common dir, a borrowed index, a nested repository, a repository's worktrees
//! with their HEADs, and the choice of the nearest indexed sibling (SPEC item 12); and, from the fork's
//! worktree-lifecycle `teardown.ts`, a worktree's repository located from its files and the version-control system,
//! the worktrees listed for a common dir, and whether a worktree is among them. Every git question goes through
//! `crate::Vcs`, `locate_repository`'s reading of the `.git` file and `commondir` included; detection is
//! best-effort, so the version-control system failing means "nothing found".

mod classify_nested_repository_vcs;
mod commit_distance;
mod common_dir_answer;
mod common_dir_answer_of;
mod detect_worktree_index_mismatch;
mod directory_identity;
mod git_commit_distance;
mod git_commit_distance_distance;
mod git_common_dir;
mod git_worktree_entry;
mod git_worktree_root;
mod identity_of;
mod list_git_worktrees;
mod list_worktrees_of_common_dir;
mod listing_verdict;
mod locate_repository;
mod located_repository;
mod nested_repository;
mod nested_repository_below;
mod nested_verdict;
mod path_identity;
mod pick_nearest_indexed_sibling;
mod same_directory;
mod same_identity;
mod sibling_index;
mod worktree_in_listing;
mod worktree_index_mismatch;
mod worktree_mismatch_notice;
mod worktree_mismatch_warning;
pub use classify_nested_repository_vcs::classify_nested_repository_vcs;
pub use commit_distance::CommitDistance;
pub use detect_worktree_index_mismatch::detect_worktree_index_mismatch;
pub use git_commit_distance::GitCommitDistance;
pub use git_common_dir::git_common_dir;
pub use git_worktree_entry::GitWorktreeEntry;
pub use git_worktree_root::git_worktree_root;
pub use list_git_worktrees::list_git_worktrees;
pub use list_worktrees_of_common_dir::list_worktrees_of_common_dir;
pub use listing_verdict::ListingVerdict;
pub use locate_repository::locate_repository;
pub use located_repository::LocatedRepository;
pub use nested_repository::NestedRepository;
pub use nested_repository_below::nested_repository_below;
pub use nested_verdict::NestedVerdict;
pub use pick_nearest_indexed_sibling::pick_nearest_indexed_sibling;
pub use sibling_index::SiblingIndex;
pub use worktree_in_listing::worktree_in_listing;
pub use worktree_index_mismatch::WorktreeIndexMismatch;
pub use worktree_mismatch_notice::worktree_mismatch_notice;
pub use worktree_mismatch_warning::worktree_mismatch_warning;
#[cfg(test)]
mod classify_nested_repository_vcs_tests;
#[cfg(test)]
mod common_dir_answer_of_tests;
#[cfg(test)]
mod detect_worktree_index_mismatch_tests;
#[cfg(test)]
mod git_commit_distance_distance_tests;
#[cfg(test)]
mod git_common_dir_tests;
#[cfg(test)]
mod git_worktree_root_tests;
#[cfg(test)]
mod identity_of_tests;
#[cfg(test)]
mod list_git_worktrees_tests;
#[cfg(test)]
mod list_worktrees_of_common_dir_tests;
#[cfg(test)]
mod nested_repository_below_tests;
#[cfg(test)]
mod path_identity_tests;
#[cfg(test)]
mod pick_nearest_indexed_sibling_tests;
#[cfg(test)]
mod same_directory_tests;
#[cfg(test)]
mod same_identity_tests;
#[cfg(test)]
mod worktree_in_listing_tests;
#[cfg(test)]
mod worktree_mismatch_notice_tests;
#[cfg(test)]
mod worktree_mismatch_warning_tests;
