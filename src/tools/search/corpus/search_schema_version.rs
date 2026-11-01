//! `SEARCH_SCHEMA_VERSION`: the sidecar format this code reads and writes.

/// The version `search_schema` declares. A reader finding another version answers as if there were no sidecar (the
/// ranker then searches without it); the writer refuses a higher one. Version 1 is the format's first.
pub(super) const SEARCH_SCHEMA_VERSION: i32 = 1;
