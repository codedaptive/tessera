//! Worktree awareness, the fork's `src/sync/worktree.ts` and the listing half of its worktree-lifecycle `git.ts`:
//! a folder's working-tree root and git common dir, a borrowed index, a nested repository, a repository's worktrees
//! with their HEADs, and the choice of the nearest indexed sibling (SPEC item 12). Every question goes through
//! `crate::Vcs` (`classify_nested_repository` takes a `crate::Git` and asks through `crate::GitAsVcs`); detection
//! is best-effort, so the version-control system failing means "nothing found".

mod classify_nested_repository;
mod classify_nested_repository_vcs;
mod commit_distance;
mod common_dir_answer;
mod common_dir_answer_of;
mod detect_worktree_index_mismatch;
mod git_commit_distance;
mod git_commit_distance_distance;
mod git_common_dir;
mod git_worktree_entry;
mod git_worktree_root;
mod list_git_worktrees;
mod nested_repository;
mod nested_repository_below;
mod nested_verdict;
mod pick_nearest_indexed_sibling;
mod same_directory;
mod sibling_index;
mod worktree_index_mismatch;
mod worktree_mismatch_notice;
mod worktree_mismatch_warning;
pub use classify_nested_repository::classify_nested_repository;
pub use classify_nested_repository_vcs::classify_nested_repository_vcs;
pub use commit_distance::CommitDistance;
pub use detect_worktree_index_mismatch::detect_worktree_index_mismatch;
pub use git_commit_distance::GitCommitDistance;
pub use git_common_dir::git_common_dir;
pub use git_worktree_entry::GitWorktreeEntry;
pub use git_worktree_root::git_worktree_root;
pub use list_git_worktrees::list_git_worktrees;
pub use nested_repository::NestedRepository;
pub use nested_repository_below::nested_repository_below;
pub use nested_verdict::NestedVerdict;
pub use pick_nearest_indexed_sibling::pick_nearest_indexed_sibling;
pub use sibling_index::SiblingIndex;
pub use worktree_index_mismatch::WorktreeIndexMismatch;
pub use worktree_mismatch_notice::worktree_mismatch_notice;
pub use worktree_mismatch_warning::worktree_mismatch_warning;
#[cfg(test)]
mod classify_nested_repository_tests;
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
mod list_git_worktrees_tests;
#[cfg(test)]
mod nested_repository_below_tests;
#[cfg(test)]
mod pick_nearest_indexed_sibling_tests;
#[cfg(test)]
mod same_directory_tests;
#[cfg(test)]
mod worktree_mismatch_notice_tests;
#[cfg(test)]
mod worktree_mismatch_warning_tests;
