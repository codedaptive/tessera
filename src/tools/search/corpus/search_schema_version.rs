//! `SEARCH_SCHEMA_VERSION`: the sidecar format this code reads and writes.

/// The version `search_schema` declares. A reader finding a version outside `OLDEST_READABLE_SEARCH_SCHEMA_VERSION` to
/// this one answers as if there were no sidecar (the ranker then searches without it); the writer refuses a higher
/// one and brings a lower one up to this (`search_schema`'s migrations). Version 1 is the format's first; version 2
/// adds `search_meta.store_revision`.
pub(super) const SEARCH_SCHEMA_VERSION: i32 = 2;
