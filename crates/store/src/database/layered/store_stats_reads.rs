//! `StatsReads for Store`: the BM25 statistics on a single layer.

use std::collections::BTreeMap;

use super::stats_reads::StatsReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::search_totals::SearchTotals;

/// Each method calls the inherent method of the same name.
impl StatsReads for Store {
    fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, StoreError> {
        Store::search_totals(self, shadowed)
    }

    fn term_document_counts(
        &self,
        terms: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        Store::term_document_counts(self, terms, shadowed)
    }

    fn prefix_document_counts(
        &self,
        prefixes: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        Store::prefix_document_counts(self, prefixes, shadowed)
    }
}
