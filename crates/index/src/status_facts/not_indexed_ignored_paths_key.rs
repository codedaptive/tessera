//! `NOT_INDEXED_IGNORED_PATHS_KEY`: the retired metadata key of the ignored-path count.

/// The retired store metadata key "not_indexed_ignored_paths". Nothing writes it: `NOT_INDEXED_IGNORED_DATA_KEY`
/// holds the ignored-path count (server spec rule 46). It exists so the closing writes can delete it, leaving an
/// index built earlier no stale count: whole-tree closing writes that can remove keys delete it, and so does a sparse
/// layer's walk.
pub const NOT_INDEXED_IGNORED_PATHS_KEY: &str = "not_indexed_ignored_paths";
