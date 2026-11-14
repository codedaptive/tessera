//! tool-support's text search: the indexed files in scope, ripgrep over them, the hit cap, and the JS pattern check.

mod batch_paths;
mod capped_hits;
mod capped_hits_add;
mod capped_hits_compare;
mod capped_hits_kept;
mod capped_hits_new;
mod capped_hits_peak;
mod default_max_hits;
mod grep_error;
mod grep_error_fmt;
mod grep_options;
mod grep_options_default;
mod grep_truncated;
mod hit_text;
mod is_canonical_indexed_path;
mod match_column;
mod normalize_grep_prefix;
mod pattern;
mod rank_paths;
pub(crate) mod raw_hit;
mod raw_search_result;
mod rg_bytes;
mod rg_program;
mod run_rg_batch;
mod search_index_text;
mod search_stage;
mod searchable_paths;
mod searchable_paths_result;
pub use batch_paths::batch_paths;
pub use capped_hits::CappedHits;
pub use default_max_hits::DEFAULT_MAX_HITS;
pub use grep_error::GrepError;
pub use grep_options::GrepOptions;
pub use grep_truncated::GrepTruncated;
pub(crate) use hit_text::hit_text;
pub use is_canonical_indexed_path::is_canonical_indexed_path;
pub(crate) use match_column::match_column;
pub use normalize_grep_prefix::normalize_grep_prefix;
pub(crate) use rank_paths::rank_paths;
pub use raw_hit::RawHit;
pub use raw_search_result::RawSearchResult;
pub use rg_program::rg_program;
pub(crate) use run_rg_batch::run_rg_batch;
pub use search_index_text::search_index_text;
pub use search_stage::search_stage;
pub(crate) use searchable_paths::searchable_paths;
#[cfg(test)]
mod batch_paths_tests;
#[cfg(test)]
mod capped_hits_add_tests;
#[cfg(test)]
mod capped_hits_compare_tests;
#[cfg(test)]
mod capped_hits_kept_tests;
#[cfg(test)]
mod capped_hits_new_tests;
#[cfg(test)]
mod capped_hits_peak_tests;
#[cfg(test)]
mod grep_error_fmt_tests;
#[cfg(test)]
mod grep_options_default_tests;
#[cfg(test)]
mod hit_text_tests;
#[cfg(test)]
mod is_canonical_indexed_path_tests;
#[cfg(test)]
mod match_column_tests;
#[cfg(test)]
mod normalize_grep_prefix_tests;
#[cfg(test)]
mod rank_paths_tests;
#[cfg(test)]
mod rg_bytes_tests;
#[cfg(test)]
mod rg_program_tests;
#[cfg(test)]
mod run_rg_batch_tests;
#[cfg(test)]
mod search_index_text_tests;
#[cfg(test)]
mod search_stage_tests;
#[cfg(test)]
mod searchable_paths_tests;
