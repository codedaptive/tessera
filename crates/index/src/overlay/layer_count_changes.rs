//! `layer_count_changes`: the not-indexed count rows a layer's closing write records and removes.

use super::folder_sparseness::FolderSparseness;
use crate::{not_indexed_pairs, NOT_INDEXED_IGNORED_PATHS_KEY, NOT_INDEXED_PASSED_OVER_KEY};
use ::source_files::ScanSkipStats;

/// The keys of a layer's own not-indexed count rows (server spec rule 46): removed when a layer is cleared for a
/// rebuild and when a sparse walk leaves it with no counts of the tree.
pub(super) const LAYER_COUNT_KEYS: &[&str] = &[NOT_INDEXED_IGNORED_PATHS_KEY, NOT_INDEXED_PASSED_OVER_KEY];

/// The count pairs to write and the count keys to remove, for a layer walked with `stats` (server spec rule 46). A
/// whole-tree walk writes both counts (`not_indexed_pairs`) and removes none. A sparse walk covers only the paths the
/// folder holds, so its counts would not be the tree's: it writes none and removes the layer's own, and the base
/// answers. An unknown answer cannot say which of those holds, so it leaves the layer's own counts as they were:
/// nothing written, nothing removed; the next walk that gets an answer settles it.
pub(super) fn layer_count_changes(
    sparseness: FolderSparseness,
    stats: &ScanSkipStats,
) -> (Vec<(&'static str, String)>, &'static [&'static str]) {
    match sparseness {
        FolderSparseness::Whole => (not_indexed_pairs(stats).into(), &[]),
        FolderSparseness::Sparse => (vec![], LAYER_COUNT_KEYS),
        FolderSparseness::Unknown => (vec![], &[]),
    }
}
