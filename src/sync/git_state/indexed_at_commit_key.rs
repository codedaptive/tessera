//! `INDEXED_AT_COMMIT_KEY`: the metadata key of the commit the index was last brought up to date at.

/// The store metadata key holding the commit a full index or a full sync last brought the index up to date at
/// (the fork's `INDEXED_AT_COMMIT_KEY`, same name, so the values mean the same). Empty while a full write is in
/// flight or after one failed: an index never claims a freshness it did not reach.
pub const INDEXED_AT_COMMIT_KEY: &str = "indexed_at_commit";
