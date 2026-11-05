//! Index: the cold build of one repository root into the store, from the fork's `ExtractionOrchestrator.indexAll`
//! (`src/extraction/index.ts`). Discovery and extraction are `crate::extract`'s, the writes `crate::store`'s, the
//! resolution `crate::resolve`'s; this module runs them in order on a bounded pool of threads. The pieces the sync
//! engine runs a re-extraction with (counting, flushing, the resolution step, the pool's shape, the clock) are
//! visible to the rest of `crate::sync`.

mod count_bundle;
mod detect_framework_names;
mod detection_context;
mod detection_context_new;
mod detection_context_resolution_context;
mod frameworks_named;
mod elapsed_ms;
mod extract_one;
mod file_bundle;
mod file_outcome;
mod flush_bundles;
mod index_options;
mod index_phase;
mod index_phase_label;
mod index_progress;
mod index_repo;
mod index_result;
mod index_timings;
mod kernel_error_entry;
mod kernel_error_outcome;
mod new_index_result;
mod now_ms;
mod pool_shape;
mod read_error_entry;
mod recorded_bundle;
mod resolution_outcome;
mod resolve_step;
mod result_outcome;
mod run_extraction_pool;
mod scan_index_paths;
mod summarize_scan_skips;
mod unrecorded_bundle;
mod unsupported_extension_count;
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

pub(in crate::sync) use count_bundle::count_bundle;
pub(in crate::sync) use detect_framework_names::detect_framework_names;
pub(in crate::sync) use detection_context::DetectionContext;
pub(in crate::sync) use frameworks_named::frameworks_named;
pub(in crate::sync) use elapsed_ms::elapsed_ms;
pub(in crate::sync) use flush_bundles::flush_bundles;
pub(in crate::sync) use new_index_result::new_index_result;
pub(in crate::sync) use now_ms::now_ms;
pub(in crate::sync) use pool_shape::pool_shape;
pub(in crate::sync) use resolve_step::resolve_step;
pub(in crate::sync) use with_bundle_batch::with_bundle_batch;

#[cfg(test)]
mod index_test_support;

#[cfg(test)]
mod detect_framework_names_tests;
#[cfg(test)]
mod detection_context_new_tests;
#[cfg(test)]
mod detection_context_resolution_context_tests;
#[cfg(test)]
mod detection_context_tests;
#[cfg(test)]
mod frameworks_named_tests;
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
mod index_phase_label_tests;
#[cfg(test)]
mod index_repo_tests;
#[cfg(test)]
mod kernel_error_entry_tests;
#[cfg(test)]
mod kernel_error_outcome_tests;
#[cfg(test)]
mod new_index_result_tests;
#[cfg(test)]
mod now_ms_tests;
#[cfg(test)]
mod pool_shape_tests;
#[cfg(test)]
mod read_error_entry_tests;
#[cfg(test)]
mod recorded_bundle_tests;
#[cfg(test)]
mod resolve_step_tests;
#[cfg(test)]
mod result_outcome_tests;
#[cfg(test)]
mod run_extraction_pool_tests;
#[cfg(test)]
mod scan_index_paths_tests;
#[cfg(test)]
mod summarize_scan_skips_tests;
#[cfg(test)]
mod unrecorded_bundle_tests;
#[cfg(test)]
mod with_bundle_batch_tests;
#[cfg(test)]
mod write_bundles_tests;
