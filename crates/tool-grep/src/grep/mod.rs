//! grep: the fork's grep-by-symbol (`src/extensions/queries/grep/`).

pub mod format;
pub mod fresh;
pub mod group;
pub mod lookup;
pub mod result;
pub mod search;

pub use fresh::file_matches_row;
pub use group::grep_index;
pub use search::{
    batch_paths, is_canonical_indexed_path, normalize_grep_prefix, search_index_text, CappedHits,
    GrepError, GrepOptions, RawHit, RawSearchResult, DEFAULT_MAX_HITS,
};
