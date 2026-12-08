//! `OLDEST_READABLE_SEARCH_SCHEMA_VERSION`: the oldest sidecar format the reader still reads.

/// Formats 1 and 2 hold the document rows and metadata the reader needs. Format 1's absent `store_revision` reads as
/// `None`; neither format's `search_terms` nor `delta_pads` is read. Both remain readable until the writer migrates
/// them to format 3 on its first write.
pub(super) const OLDEST_READABLE_SEARCH_SCHEMA_VERSION: i32 = 1;
