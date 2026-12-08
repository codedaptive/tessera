//! `INDEXED_AT_COMMIT_KEY`: the `project_metadata` key of the version-control revision an index records.

/// Its value is the revision the index was last brought up to date at (server spec rules 11 and 52). The index
/// crate re-exports it (crates/index/src/git_state/indexed_at_commit_key.rs) and its builds and syncs write the
/// value; the store reads it for `LayerStamps` and refuses a removal list that names it.
pub const INDEXED_AT_COMMIT_KEY: &str = "indexed_at_commit";
