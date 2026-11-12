//! `SEARCH_COUNTS_PENDING_KEY`: the `project_metadata` key that marks BM25 counts not built yet.

/// Set to `1` by the version 3 migration on an index that already holds nodes (`search_counts_migration`), and
/// deleted by the writer open's count backfill in the transaction that builds them (`backfill_search_counts`).
/// While it is set, the count reads refuse to answer (`Store::require_search_counts`).
pub(in crate::database) const SEARCH_COUNTS_PENDING_KEY: &str = "search_counts_pending";
