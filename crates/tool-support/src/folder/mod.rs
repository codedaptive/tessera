//! Partial folders: whether the index root holds only part of the repository, how many of the repository's paths it
//! does not hold, and the texts that say so.

mod append_partial_index_sign;
mod git_sparse_checkout;
mod is_outside_folder;
mod is_partial_folder;
mod is_partial_index;
mod jj_sparse_prefixes;
mod outside_folder_text;
mod partial_index_sign;
mod paths_outside_prefixes;
mod unheld_path_count;
pub use append_partial_index_sign::append_partial_index_sign;
pub(crate) use git_sparse_checkout::git_sparse_checkout;
pub use is_outside_folder::is_outside_folder;
pub use is_partial_folder::is_partial_folder;
pub use is_partial_index::is_partial_index;
pub(crate) use jj_sparse_prefixes::jj_sparse_prefixes;
pub use outside_folder_text::outside_folder_text;
pub use partial_index_sign::PARTIAL_INDEX_SIGN;
pub(crate) use paths_outside_prefixes::paths_outside_prefixes;
pub use unheld_path_count::unheld_path_count;
#[cfg(test)]
mod append_partial_index_sign_tests;
#[cfg(test)]
mod jj_sparse_prefixes_tests;
#[cfg(test)]
mod outside_folder_text_tests;
#[cfg(test)]
mod partial_index_sign_tests;
#[cfg(test)]
mod paths_outside_prefixes_tests;
