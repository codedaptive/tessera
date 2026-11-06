//! grep: the fork's grep-by-symbol (`src/extensions/queries/grep/`).

pub mod format;
pub mod fresh;
pub mod group;
pub mod lookup;
pub mod result;
pub mod search;
pub use fresh::file_matches_row;
pub use group::grep_index;
pub use search::batch_paths;
pub use search::is_canonical_indexed_path;
pub use search::normalize_grep_prefix;
pub use search::search_index_text;
pub use search::CappedHits;
pub use search::GrepError;
pub use search::GrepOptions;
pub use search::RawHit;
pub use search::RawSearchResult;
pub use search::DEFAULT_MAX_HITS;
