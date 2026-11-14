//! grep: the fork's grep-by-symbol (`src/extensions/queries/grep/`).

pub mod format;
pub mod fresh;
pub mod group;
pub mod lookup;
pub mod result;
pub use fresh::file_matches_row;
pub use group::grep_index;
pub use ::tool_support::text_search::batch_paths;
pub use ::tool_support::text_search::is_canonical_indexed_path;
pub use ::tool_support::text_search::normalize_grep_prefix;
pub use ::tool_support::text_search::search_index_text;
pub use ::tool_support::text_search::CappedHits;
pub use ::tool_support::text_search::GrepError;
pub use ::tool_support::text_search::GrepOptions;
pub use ::tool_support::text_search::RawHit;
pub use ::tool_support::text_search::RawSearchResult;
pub use ::tool_support::text_search::DEFAULT_MAX_HITS;
