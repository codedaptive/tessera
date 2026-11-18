//! `backfill_search_counts`: inside a write transaction, build every node's BM25 counts from scratch.

use persistence_kit::{RowStore, StoragePredicate};

use crate::database::base::store_error::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::search_counts::search_counts_pending_key::SEARCH_COUNTS_PENDING_KEY;
use crate::database::search_counts::write_search_counts::write_search_counts;
use crate::row::node_from_row;

/// The most nodes whose counts one `write_search_counts` call writes. Each call sorts all its nodes' `search_terms`
/// rows before inserting them, so the chunk bounds how many of those rows are held at once on a large index.
const BACKFILL_CHUNK_NODES: usize = 10_000;

/// On `rows` (the caller's transaction): delete every `search_lengths` and `search_terms` row, write the counts of
/// every stored node (`write_search_counts`, `BACKFILL_CHUNK_NODES` nodes per call), and delete
/// `SEARCH_COUNTS_PENDING_KEY`. The writer open runs it through `Store::write_transaction` when the version 3
/// migration flagged the index; an error rolls all of it back and leaves the flag for the next open. Every node is
/// read in one query: this runs once per index.
pub(in crate::database) fn backfill_search_counts(rows: &dyn RowStore) -> Result<(), StoreError> {
    for table in ["search_lengths", "search_terms"] {
        rows.delete(table, &StoragePredicate::IsTrue)
            .map_err(StoreError::Kit)?;
    }
    let nodes = query_mapped(rows, "nodes", None, &[], None, node_from_row)?;
    for chunk in nodes.chunks(BACKFILL_CHUNK_NODES) {
        write_search_counts(rows, &chunk.iter().collect::<Vec<_>>())?;
    }
    rows.delete(
        "project_metadata",
        &text_eq("project_metadata", "key", SEARCH_COUNTS_PENDING_KEY),
    )
    .map_err(StoreError::Kit)?;
    Ok(())
}
