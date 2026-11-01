//! `OLDEST_READABLE_SEARCH_SCHEMA_VERSION`: the oldest sidecar format the reader still reads.

/// Format 1 differs from the current one only by lacking `search_meta.store_revision`, which reads as `None`, so a
/// reader answers from a format-1 sidecar until the writer's next open migrates it.
pub(super) const OLDEST_READABLE_SEARCH_SCHEMA_VERSION: i32 = 1;
