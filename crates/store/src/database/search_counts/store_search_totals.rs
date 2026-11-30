//! `Store::search_totals`: this layer's BM25 collection totals, net of shadowed files.

use persistence_kit::{RowStore, StoragePredicate};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::StatsReads;
use crate::database::query::projected::projected;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::search_counts::count_net_of_shadowed::count_net_of_shadowed;
use crate::database::search_counts::search_totals::SearchTotals;
use crate::row::RowError;
use crate::row::SqlValue;

impl Store {
    /// The live nodes whose file is not in `shadowed` (empty: every live node) and the sum of their token counts,
    /// from `search_lengths`. `documents` is a `COUNT(*)`; `tokens` reads `length` of every such row (the Kit has
    /// no `SUM`), so it costs one row per live node. Shadowed files are counted out per chunk of paths; repeated
    /// and unknown paths change nothing. `StoreError::Unreadable` while the counts are not built
    /// (`require_search_counts`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`StatsReads
    /// for LayeredStore`).
    pub fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return StatsReads::search_totals(layer, shadowed);
        }
        self.require_search_counts()?;
        let rows = self.rows();
        let documents =
            count_net_of_shadowed(rows.as_ref(), "search_lengths", &StoragePredicate::IsTrue, shadowed)?;
        let mut tokens = sum_of_lengths(rows.as_ref(), &StoragePredicate::IsTrue)?;
        for chunk in text_in_chunks("search_lengths", "file_path", shadowed) {
            tokens = tokens.saturating_sub(sum_of_lengths(rows.as_ref(), &chunk)?);
        }
        Ok(SearchTotals { documents, tokens })
    }
}

/// The sum of `length` over the `search_lengths` rows matching `predicate`. A `length` that is not a
/// non-negative integer fails the call: the store writes only token counts there, so it is corruption.
fn sum_of_lengths(rows: &dyn RowStore, predicate: &StoragePredicate) -> Result<u64, StoreError> {
    let mut sum = 0u64;
    for row in projected(rows, "search_lengths", &["length"], predicate)? {
        match row.get("length") {
            Some(SqlValue::Integer(length)) if *length >= 0 => sum += length.unsigned_abs(),
            found => {
                return Err(StoreError::Row(RowError::WrongType {
                    column: "length",
                    expected: "integer",
                    found: found.cloned().unwrap_or(SqlValue::Null),
                }))
            }
        }
    }
    Ok(sum)
}
