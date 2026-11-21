//! `SEARCH_COUNTS_PENDING_KEY`: the `project_metadata` key that marks BM25 counts not built yet.

/// Set to `1` by the writer open on a new index file, and by the version 3 migration on an index that already holds
/// nodes (`search_counts_migration`); deleted in the transaction that builds the counts (`Store::fill_search_counts`)
/// and when an overlay is created (`LayeredStore::create`). While it is set, a batch writes no counts
/// (`insert_nodes`) and the count reads refuse to answer (`Store::require_search_counts`).
pub(in crate::database) const SEARCH_COUNTS_PENDING_KEY: &str = "search_counts_pending";
