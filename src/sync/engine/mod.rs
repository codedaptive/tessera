//! Engine: incremental sync of an index with its tree, from the fork's `ExtractionOrchestrator.sync` and its
//! helpers (`src/extraction/index.ts`). Whole-tree syncs (`sync_repo`) heal wiped zero-node rows before loading
//! tracked records. Reconciles of the whole tree or the paths a change set names (`sync_paths`) pre-filter by size
//! and nonzero whole-ms mtime, then compare content hashes; a matching hash under a new stat refreshes only the stat.
//! Removed files' rows are deleted and
//! other files' edges into them resurrected as references; added and modified files are extracted and written with
//! the cold build's pieces, other files' edges into them moved onto the new nodes, each file's old rows deleted in
//! the transaction that writes its new ones; the pending references are resolved with the cold build's resolution
//! step; the search sidecar gets one batch after the store's commits. The status counts share one tracked-first,
//! full-content scan without index-record writes or healing (SQLite may still create WAL/shared-memory files).
//! `changes_since_index` shares pending work per lexically resolved root within the first caller's time bound;
//! `count_changes_since_index` runs inline on the caller's connection without a bound or worker slot.
//! `end_freshness_measurements` requests stop for all live workers, then joins each with no total time bound.
//! Discovery absence counts a tracked file as removed; a file lost between discovery and reading is skipped for
//! that count, unlike per-path reconciliation.

mod bounded_measurement;
mod changes_since_index;
mod changes_since_index_options;
mod changes_since_index_options_default;
mod classify_discovered_path;
mod classify_path;
mod count_change_core;
mod count_changes_since_index;
mod default_measurement_timeout;
mod end_freshness_measurements;
mod heal_zero_node_rows;
mod incoming_edge;
mod incoming_edges;
mod load_timeout;
mod measurement_admission;
mod measurement_pending;
#[cfg(test)]
mod measurement_phase;
mod measurement_registry;
mod measurement_root;
mod measurement_settlement;
mod measurement_shutdown;
mod measurement_stop;
mod measurement_worker;
mod merge_candidates;
mod pair_reindexed_nodes;
mod path_change;
mod pending_change_counts;
mod prepare_replacement;
mod reattach_edges;
mod reconcile;
mod reextract;
mod refresh_stats;
mod remove_files;
mod remove_tracked;
mod replace_bundles;
mod replacement_report;
mod run_sync;
mod set_default_measurement_timeout;
mod store_timeout;
mod sync_candidate;
mod sync_framework_names;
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
pub use count_changes_since_index::count_changes_since_index;
pub use end_freshness_measurements::end_freshness_measurements;
pub use pending_change_counts::PendingChangeCounts;
pub use set_default_measurement_timeout::set_default_measurement_timeout;
pub use sync_paths::sync_paths;
pub use sync_repo::sync_repo;
pub use sync_result::SyncResult;

#[cfg(test)]
mod engine_test_support;
#[cfg(test)]
mod measurement_test_support;
#[cfg(test)]
pub(crate) use measurement_test_support::probe as measurement_test_lock;

#[cfg(test)]
mod bounded_measurement_tests;
#[cfg(test)]
mod changes_since_index_options_default_tests;
#[cfg(test)]
mod changes_since_index_options_tests;
#[cfg(test)]
mod changes_since_index_tests;
#[cfg(test)]
mod classify_discovered_path_tests;
#[cfg(test)]
mod classify_path_tests;
#[cfg(test)]
mod count_change_core_tests;
#[cfg(test)]
mod count_changes_since_index_tests;
#[cfg(test)]
mod default_measurement_timeout_tests;
#[cfg(test)]
mod end_freshness_measurements_tests;
#[cfg(test)]
mod heal_zero_node_rows_tests;
#[cfg(test)]
mod incoming_edges_tests;
#[cfg(test)]
mod load_timeout_tests;
#[cfg(test)]
mod measurement_admission_tests;
#[cfg(test)]
mod measurement_pending_tests;
#[cfg(test)]
mod measurement_phase_tests;
#[cfg(test)]
mod measurement_registry_tests;
#[cfg(test)]
mod measurement_root_tests;
#[cfg(test)]
mod measurement_settlement_tests;
#[cfg(test)]
mod measurement_shutdown_tests;
#[cfg(test)]
mod measurement_stop_tests;
#[cfg(test)]
mod measurement_test_support_tests;
#[cfg(test)]
mod measurement_worker_tests;
#[cfg(test)]
mod merge_candidates_tests;
#[cfg(test)]
mod pair_reindexed_nodes_tests;
#[cfg(test)]
mod pending_change_counts_tests;
#[cfg(test)]
mod prepare_replacement_tests;
#[cfg(test)]
mod reattach_edges_tests;
#[cfg(test)]
mod reconcile_tests;
#[cfg(test)]
mod reextract_tests;
#[cfg(test)]
mod refresh_stats_tests;
#[cfg(test)]
mod remove_files_tests;
#[cfg(test)]
mod remove_tracked_tests;
#[cfg(test)]
mod replace_bundles_tests;
#[cfg(test)]
mod run_sync_tests;
#[cfg(test)]
mod set_default_measurement_timeout_tests;
#[cfg(test)]
mod store_timeout_tests;
#[cfg(test)]
mod sync_framework_names_tests;
#[cfg(test)]
mod sync_paths_tests;
#[cfg(test)]
mod sync_repo_tests;
#[cfg(test)]
mod sync_run_cancelled_tests;
#[cfg(test)]
mod whole_tree_candidates_tests;
