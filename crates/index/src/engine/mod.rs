//! index's modules from the sync lane.

mod classify_path;
mod incoming_edge;
mod incoming_edges;
mod pair_reindexed_nodes;
mod prepare_replacement;
mod reattach_edges;
mod reconcile;
mod reextract;
mod remove_files;
mod remove_tracked;
mod replace_bundles;
mod replacement_report;
mod run_sync;
mod sync_paths;
mod sync_plan;
mod sync_repo;
mod sync_result;
mod sync_run;
mod sync_run_cancelled;
mod sync_scope;
pub use sync_paths::sync_paths;
pub use sync_repo::sync_repo;
pub use sync_result::SyncResult;
#[cfg(any(test, feature = "test-support"))]
pub mod engine_test_support;
#[cfg(test)]
mod classify_path_tests;
#[cfg(test)]
mod incoming_edges_tests;
#[cfg(test)]
mod pair_reindexed_nodes_tests;
#[cfg(test)]
mod prepare_replacement_tests;
#[cfg(test)]
mod reattach_edges_tests;
#[cfg(test)]
mod reconcile_tests;
#[cfg(test)]
mod reextract_tests;
#[cfg(test)]
mod remove_files_tests;
#[cfg(test)]
mod remove_tracked_tests;
#[cfg(test)]
mod replace_bundles_tests;
#[cfg(test)]
mod run_sync_tests;
#[cfg(test)]
mod sync_paths_tests;
#[cfg(test)]
mod sync_repo_tests;
#[cfg(test)]
mod sync_run_cancelled_tests;
