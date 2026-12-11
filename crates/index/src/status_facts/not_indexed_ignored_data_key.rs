//! `NOT_INDEXED_IGNORED_DATA_KEY`: the metadata key of how many paths the last whole-tree walk left out as ignored.

/// The store metadata key holding how many paths the last whole-tree walk left out because something ignores them
/// (`ScanSkipStats::ignored_paths`; a folder ignored whole counts once), as a decimal string, "0" when none. Every
/// ignored path counts as data, whatever its extension (server spec rule 46). Cold builds, whole-tree syncs,
/// whole-tree folds and layer builds write it in their closing write, layer builds only when `folder_is_sparse` says
/// the folder holds the whole tree; a sparse layer's walk removes it.
pub const NOT_INDEXED_IGNORED_DATA_KEY: &str = "not_indexed_ignored_data";
