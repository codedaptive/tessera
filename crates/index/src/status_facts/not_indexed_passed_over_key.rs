//! `NOT_INDEXED_PASSED_OVER_KEY`: the metadata key of how many files the last whole-tree walk passed over.

/// The store metadata key holding how many files the last whole-tree walk passed over for their extension (the sum of
/// `ScanSkipStats::unsupported_by_extension`; names with no extension and dotfiles are not tallied by discovery), as
/// a decimal string, "0" when none. Cold builds, whole-tree syncs, whole-tree folds and layer
/// builds write it in their closing write, layer builds only when `folder_is_sparse` says the folder holds the whole
/// tree (server spec rule 46).
pub const NOT_INDEXED_PASSED_OVER_KEY: &str = "not_indexed_passed_over";
