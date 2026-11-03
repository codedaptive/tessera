//! Engine: incremental sync of an index with its tree, from the fork's `ExtractionOrchestrator.sync` and its
//! helpers (`src/extraction/index.ts`). A whole-tree reconcile (`sync_repo`) or the paths a change set names
//! (`sync_paths`) are classified by content hash against the store's records; removed files' rows are deleted and
//! other files' edges into them resurrected as references; added and modified files are extracted and written with
//! the cold build's pieces, other files' edges into them moved onto the new nodes, each file's old rows deleted in
//! the transaction that writes its new ones; the pending references are resolved with the cold build's resolution
//! step; the search sidecar gets one batch after the store's commits. `changes_since_index` uses the status
//! full-scan fallback, writing nothing, within a time bound: discovery absence removes a tracked file, but a file
//! lost between discovery and reading is skipped for that count, unlike per-path reconciliation.

mod bounded_measurement;
mod changes_since_index;
mod changes_since_index_options;
mod changes_since_index_options_default;
mod classify_discovered_path;
mod classify_path;
mod incoming_edge;
mod incoming_edges;
mod pair_reindexed_nodes;
mod path_change;
mod pending_change_counts;
mod prepare_replacement;
mod reattach_edges;
mod reconcile;
mod reextract;
mod remove_files;
mod remove_tracked;
mod replace_bundles;
mod replacement_report;
mod run_sync;
mod sync_candidate;
mod sync_paths;
mod sync_plan;
mod sync_repo;
mod sync_result;
mod sync_run;
mod sync_run_cancelled;
mod sync_scope;
mod whole_tree_candidates;

pub use changes_since_index::changes_since_index;
pub use changes_since_index_options::ChangesSinceIndexOptions;
pub use pending_change_counts::PendingChangeCounts;
pub use sync_paths::sync_paths;
pub use sync_repo::sync_repo;
pub use sync_result::SyncResult;

#[cfg(test)]
mod engine_test_support;

#[cfg(test)]
mod bounded_measurement_tests;
#[cfg(test)]
mod changes_since_index_options_tests;
#[cfg(test)]
mod pending_change_counts_tests;
#[cfg(test)]
mod changes_since_index_options_default_tests;
#[cfg(test)]
mod changes_since_index_tests;
#[cfg(test)]
mod classify_discovered_path_tests;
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
#[cfg(test)]
mod whole_tree_candidates_tests;
