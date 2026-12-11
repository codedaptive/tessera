//! `SEARCH_SCHEMA_VERSION`: the sidecar format this code reads and writes.

/// The version `search_schema` declares. A reader finding a version outside `OLDEST_READABLE_SEARCH_SCHEMA_VERSION` to
/// this one answers as if there were no sidecar (the ranker then searches without it); the writer refuses a higher
/// one and migrates a lower one to this. Format 1 is the first, format 2 adds `search_meta.store_revision`, format 3
/// has only the document rows and metadata (vocabulary and match sets come from the Kit's built index), and format 4
/// adds `search_meta.stamp_basis`, naming the store counter the stamp was taken from.
pub(super) const SEARCH_SCHEMA_VERSION: i32 = 4;
