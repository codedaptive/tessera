//! Index: the cold build of one repository root into the store, from the fork's `ExtractionOrchestrator.indexAll`
//! (`src/extraction/index.ts`). Discovery and extraction are `::source_files`' and `::extract`'s, the writes `::store`'s, the
//! resolution `::resolve`'s; this module runs them in order on a bounded pool of threads. The pieces the sync
//! engine runs a re-extraction with are shared within this crate.

mod abandon_multiplier;
mod append_frameworks;
mod count_bundle;
mod detect_framework_names;
mod detection_context;
mod detection_context_new;
mod detection_context_resolution_context;
mod elapsed_ms;
mod extract_from_source;
mod extract_one;
mod file_bundle;
mod file_outcome;
mod flush_bundles;
mod framework_reference;
mod frameworks_named;
mod index_options;
mod index_phase;
mod index_pool_events;
mod index_progress;
mod index_repo;
mod index_result;
mod index_timings;
mod kernel_error_entry;
mod kernel_error_outcome;
mod lock_pool;
mod new_index_result;
mod now_ms;
mod parse_budget;
mod parse_timeout_entry;
mod pool_events;
mod pool_shape;
mod pool_slot;
mod pool_stack_bytes;
mod read_error_entry;
mod recorded_bundle;
mod resolution_outcome;
mod resolve_scoped_step;
mod resolve_step;
mod result_outcome;
mod run_extraction_pool;
mod run_watched_pool;
mod scan_index_paths;
mod settle_watched_pool;
mod spawn_watched_worker;
mod summarize_scan_skips;
mod synthesis_step;
mod timed_out_bundle;
mod unrecorded_bundle;
mod unsupported_extension_count;
mod wait_for_head;
mod watched_pool;
mod watched_state;
mod with_bundle_batch;
mod write_bundles;
pub use extract_one::extract_one;
pub use file_bundle::FileBundle;
pub use file_outcome::FileOutcome;
pub use index_options::IndexOptions;
pub use index_phase::IndexPhase;
pub use index_progress::IndexProgress;
pub use index_repo::index_repo;
pub use index_result::IndexResult;
pub use index_timings::IndexTimings;
pub use kernel_error_entry::kernel_error_entry;
pub use resolution_outcome::ResolutionOutcome;
pub use run_extraction_pool::run_extraction_pool;
pub use unsupported_extension_count::UnsupportedExtensionCount;
pub use write_bundles::write_bundles;
pub(crate) use count_bundle::count_bundle;
pub(crate) use detect_framework_names::detect_framework_names;
pub(crate) use detection_context::DetectionContext;
pub(crate) use frameworks_named::frameworks_named;
pub(crate) use elapsed_ms::elapsed_ms;
pub(crate) use flush_bundles::flush_bundles;
pub use new_index_result::new_index_result;
pub use now_ms::now_ms;
pub(crate) use parse_budget::parse_budget;
pub(crate) use parse_timeout_entry::parse_timeout_entry;
pub(crate) use pool_events::PoolEvents;
pub(crate) use pool_shape::pool_shape;
pub(crate) use resolve_scoped_step::resolve_scoped_step;
pub(crate) use resolve_step::resolve_step;
pub(crate) use run_watched_pool::run_watched_pool;
pub(crate) use synthesis_step::synthesis_step;
pub(crate) use with_bundle_batch::with_bundle_batch;
#[cfg(test)]
mod index_test_support;
#[cfg(test)]
mod count_bundle_tests;
#[cfg(test)]
mod elapsed_ms_tests;
#[cfg(test)]
mod extract_one_tests;
#[cfg(test)]
mod flush_bundles_tests;
#[cfg(test)]
mod index_options_tests;
#[cfg(test)]
mod index_repo_tests;
#[cfg(test)]
mod kernel_error_entry_tests;
#[cfg(test)]
mod new_index_result_tests;
#[cfg(test)]
mod now_ms_tests;
#[cfg(test)]
mod pool_shape_tests;
#[cfg(test)]
mod resolve_scoped_step_tests;
#[cfg(test)]
mod resolve_step_tests;
#[cfg(test)]
mod synthesis_step_tests;
#[cfg(test)]
mod result_outcome_tests;
#[cfg(test)]
mod run_extraction_pool_tests;
#[cfg(test)]
mod scan_index_paths_tests;
#[cfg(test)]
mod summarize_scan_skips_tests;
#[cfg(test)]
mod with_bundle_batch_tests;
#[cfg(test)]
mod write_bundles_tests;

#[cfg(test)]
mod detect_framework_names_tests;
#[cfg(test)]
mod detection_context_tests;
#[cfg(test)]
mod detection_context_new_tests;
#[cfg(test)]
mod detection_context_resolution_context_tests;
#[cfg(test)]
mod frameworks_named_tests;
#[cfg(test)]
mod kernel_error_outcome_tests;
#[cfg(test)]
mod read_error_entry_tests;
#[cfg(test)]
mod recorded_bundle_tests;
#[cfg(test)]
mod unrecorded_bundle_tests;
#[cfg(test)]
mod framework_reference_tests;
#[cfg(test)]
mod append_frameworks_tests;
#[cfg(test)]
mod extract_from_source_tests;
#[cfg(test)]
mod run_watched_pool_tests;
#[cfg(test)]
mod parse_budget_tests;
#[cfg(test)]
mod parse_timeout_entry_tests;
#[cfg(test)]
mod index_pool_events_tests;
