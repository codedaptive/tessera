//! `not_indexed_pairs`: the two not-indexed counts of a whole-tree walk, as metadata pairs.

use crate::{NOT_INDEXED_IGNORED_PATHS_KEY, NOT_INDEXED_PASSED_OVER_KEY};
use ::source_files::ScanSkipStats;

/// The pairs a whole-tree walk's closing write records from `stats` (server spec rule 46): the ignored paths under
/// `NOT_INDEXED_IGNORED_PATHS_KEY`, then the files passed over for their extension, summed across extensions, under
/// `NOT_INDEXED_PASSED_OVER_KEY`; each a decimal string, "0" when none.
pub(crate) fn not_indexed_pairs(stats: &ScanSkipStats) -> [(&'static str, String); 2] {
    [
        (NOT_INDEXED_IGNORED_PATHS_KEY, stats.ignored_paths.to_string()),
        (NOT_INDEXED_PASSED_OVER_KEY, stats.unsupported_by_extension.values().sum::<usize>().to_string()),
    ]
}
