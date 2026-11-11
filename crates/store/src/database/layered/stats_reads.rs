//! `StatsReads`: the BM25 statistics of one layer.

use std::collections::BTreeMap;

use crate::database::base::store_error::StoreError;
use crate::database::search_counts::search_totals::SearchTotals;

/// The counts search's BM25 needs from one layer, net of the files a layer above it holds (`shadowed`), so layers
/// combine by addition: merged = the sum over layers of `layer.counts(paths held by the layers above it)` (D4 as
/// amended by S-94). Terms and prefixes are FTS tokens already (`node_search_tokens`); phrase document frequency is
/// search's. On a single layer each method answers as the `Store` method of the same name.
pub trait StatsReads {
    /// Live nodes of this layer whose file_path is NOT in `shadowed` (empty: every live node), and their tokens.
    fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, StoreError>;
    /// One entry per distinct term given: how many of those nodes have that exact token.
    fn term_document_counts(
        &self,
        terms: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError>;
    /// One entry per distinct prefix given: how many of those nodes have at least one token that starts with it
    /// (a node with several such tokens counts once). The empty prefix counts nodes with any token.
    fn prefix_document_counts(
        &self,
        prefixes: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError>;
}
