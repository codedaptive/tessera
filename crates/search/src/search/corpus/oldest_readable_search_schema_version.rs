//! `OLDEST_READABLE_SEARCH_SCHEMA_VERSION`: the oldest sidecar format the reader still reads.

/// Formats 1 to 3 hold the document rows and metadata the reader needs. Format 1's absent `store_revision` reads as
/// `None`, and their absent `stamp_basis` as a stamp with no basis named; formats 1 and 2's `search_terms` and
/// `delta_pads` are not read. All remain readable until the writer migrates them to the current format on its first
/// write.
pub(super) const OLDEST_READABLE_SEARCH_SCHEMA_VERSION: i32 = 1;
