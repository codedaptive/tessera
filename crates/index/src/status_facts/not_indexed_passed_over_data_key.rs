//! `NOT_INDEXED_PASSED_OVER_DATA_KEY`: the metadata key of how many data files the last whole-tree walk passed over.

/// The store metadata key holding how many data, config, markup or prose files the last whole-tree walk passed over
/// for their extension (`ScanSkipStats::passed_over_data`), as a decimal string, "0" when none. Cold builds,
/// whole-tree syncs, whole-tree folds and layer builds write it in their closing write, layer builds only when
/// `folder_is_sparse` says the folder holds the whole tree; a sparse layer's walk removes it (server spec rule 46).
pub const NOT_INDEXED_PASSED_OVER_DATA_KEY: &str = "not_indexed_passed_over_data";
