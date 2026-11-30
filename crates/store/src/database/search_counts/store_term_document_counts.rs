//! `Store::term_document_counts`: how many of this layer's nodes hold each term, net of shadowed files.

use std::collections::BTreeMap;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::StatsReads;
use crate::database::query::text_eq::text_eq;
use crate::database::search_counts::count_net_of_shadowed::count_net_of_shadowed;

impl Store {
    /// One entry per distinct term of `terms`: how many live nodes whose file is not in `shadowed` have that exact
    /// token (`search_terms` holds a node's distinct tokens, so a node counts once however often the term occurs).
    /// Terms are FTS tokens already; matching is exact text equality, and an unmatched term maps to 0. One indexed
    /// `COUNT(*)` per term, plus one per term and chunk of shadowed paths. `StoreError::Unreadable` while the counts
    /// are not built (`require_search_counts`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`StatsReads
    /// for LayeredStore`).
    pub fn term_document_counts(
        &self,
        terms: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return StatsReads::term_document_counts(layer, terms, shadowed);
        }
        self.require_search_counts()?;
        let rows = self.rows();
        let mut counts = BTreeMap::new();
        for term in terms {
            if counts.contains_key(*term) {
                continue;
            }
            let predicate = text_eq("search_terms", "term", term);
            let count = count_net_of_shadowed(rows.as_ref(), "search_terms", &predicate, shadowed)?;
            counts.insert(term.to_string(), count);
        }
        Ok(counts)
    }
}
