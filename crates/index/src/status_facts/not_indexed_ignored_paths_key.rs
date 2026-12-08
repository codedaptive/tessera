//! `NOT_INDEXED_IGNORED_PATHS_KEY`: the metadata key of how many paths the last whole-tree walk left out as ignored.

/// The store metadata key holding how many paths the last whole-tree walk left out because something ignores them
/// (`ScanSkipStats::ignored_paths`; a folder ignored whole counts once), as a decimal string, "0" when none. Cold
/// builds, whole-tree syncs, whole-tree folds and layer builds write it in their closing write, unless the layer's
/// `folder_is_sparse` says its folder is sparse (server spec rule 46).
pub const NOT_INDEXED_IGNORED_PATHS_KEY: &str = "not_indexed_ignored_paths";
