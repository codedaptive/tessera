//! Project-level index operations shared by builder jobs and one-shot callers; locks remain caller-owned.

mod build_project_index;
mod cold_build_files_per_batch;
pub mod compact_search;
mod discard_project_index;
pub mod open_hold_search;
mod project_index_error;
mod project_index_error_display;
mod project_index_error_source;
pub mod settle_search;
mod sync_project_index;
pub mod sync_project_with_store;
pub use build_project_index::build_project_index;
pub use cold_build_files_per_batch::COLD_BUILD_FILES_PER_BATCH;
pub use compact_search::compact_search;
pub use discard_project_index::discard_project_index;
pub use open_hold_search::open_hold_search;
pub use project_index_error::ProjectIndexError;
pub use settle_search::settle_search;
pub use sync_project_index::sync_project_index;
pub use sync_project_with_store::sync_project_with_store;
#[cfg(test)]
mod build_project_index_tests;
#[cfg(test)]
mod cold_build_files_per_batch_tests;
#[cfg(test)]
mod compact_search_tests;
#[cfg(test)]
mod discard_project_index_tests;
#[cfg(test)]
mod open_hold_search_tests;
#[cfg(test)]
mod project_index_error_display_tests;
#[cfg(test)]
mod project_index_error_source_tests;
#[cfg(test)]
mod settle_search_tests;
#[cfg(test)]
mod sync_project_index_tests;
#[cfg(test)]
mod sync_project_with_store_tests;
