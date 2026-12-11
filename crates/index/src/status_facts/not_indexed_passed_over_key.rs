//! `NOT_INDEXED_PASSED_OVER_KEY`: the metadata key of how many code files the last whole-tree walk passed over.

/// The store metadata key holding how many source files the last whole-tree walk passed over for their extension
/// (`ScanSkipStats::passed_over_code`: server spec rule 46's files in a language Ting does not parse; names with no
/// extension and dotfiles are not tallied by discovery), as a decimal string, "0" when none. Data files passed over
/// go under `NOT_INDEXED_PASSED_OVER_DATA_KEY`. Cold builds, whole-tree syncs, whole-tree folds and layer builds
/// write it in their closing write, layer builds only when `folder_is_sparse` says the folder holds the whole tree; a
/// sparse layer's walk removes it.
pub const NOT_INDEXED_PASSED_OVER_KEY: &str = "not_indexed_passed_over";
