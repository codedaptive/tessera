//! The repo anchor and the one call guard: the launch directory fixes the repository a session answers for,
//! and every tool call names a `projectPath` inside it (spec items 4, 6 and 8).

#[cfg(test)]
mod unsafe_index_root_reason_tests;
pub mod nearest_index_root;
pub use nearest_index_root::nearest_index_root;
#[cfg(test)]
mod nearest_index_root_tests;
pub mod unsafe_index_root_reason;
pub use unsafe_index_root_reason::unsafe_index_root_reason;
pub mod git_root_by_stat;
pub mod index_root_admission;
pub mod select_index_root_for_call;
mod select_index_root_with_git;
mod is_inside_anchor;
mod missing_project_path_text;
mod repo_anchor;
pub mod resolve_repo_anchor;
pub mod session_call_guard;
pub use git_root_by_stat::git_root_by_stat;
pub use index_root_admission::index_root_admission;
pub use select_index_root_for_call::select_index_root_for_call;
pub use is_inside_anchor::is_inside_anchor;
pub use missing_project_path_text::MISSING_PROJECT_PATH_TEXT;
pub use repo_anchor::RepoAnchor;
pub use resolve_repo_anchor::resolve_repo_anchor;
pub use session_call_guard::session_call_guard;
#[cfg(test)]
mod git_root_by_stat_tests;
#[cfg(test)]
mod index_root_admission_tests;
#[cfg(test)]
mod is_inside_anchor_tests;
#[cfg(test)]
mod missing_project_path_text_tests;
#[cfg(test)]
mod repo_anchor_tests;
#[cfg(test)]
mod resolve_repo_anchor_tests;
#[cfg(test)]
mod session_call_guard_tests;
#[cfg(test)]
mod select_index_root_for_call_tests;
#[cfg(test)]
mod select_index_root_with_git_tests;
#[cfg(test)]
mod patient_git;
#[cfg(test)]
mod patient_git_tests;
