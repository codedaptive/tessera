//! `StatsReads for LayeredStore`: the BM25 statistics of a stack.

use std::collections::BTreeMap;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::StatsReads;
use crate::database::search_counts::search_totals::SearchTotals;

/// Layers combine by addition (S-94): each answer is the base's, net of `shadowed` and of this overlay's own shadowed
/// paths, plus the overlay's, net of `shadowed`; maps add entry by entry. Each runs the pin check
/// (`shadowed_reads`) first.
impl StatsReads for LayeredStore {
    fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, StoreError> {
        let below = shadowed_below(self, shadowed)?;
        let base = self.base.search_totals(&as_strs(&below))?;
        let overlay = self.overlay.search_totals(shadowed)?;
        Ok(SearchTotals { documents: base.documents + overlay.documents, tokens: base.tokens + overlay.tokens })
    }

    fn term_document_counts(
        &self,
        terms: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        let below = shadowed_below(self, shadowed)?;
        let base = self.base.term_document_counts(terms, &as_strs(&below))?;
        Ok(added(base, self.overlay.term_document_counts(terms, shadowed)?))
    }

    fn prefix_document_counts(
        &self,
        prefixes: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        let below = shadowed_below(self, shadowed)?;
        let base = self.base.prefix_document_counts(prefixes, &as_strs(&below))?;
        Ok(added(base, self.overlay.prefix_document_counts(prefixes, shadowed)?))
    }
}

/// The paths the base's counts must leave out: `shadowed` (held by the layers above `layer`) and `layer`'s own
/// shadowed paths. Runs the pin check.
fn shadowed_below(layer: &LayeredStore, shadowed: &[&str]) -> Result<Vec<String>, StoreError> {
    let mut paths = layer.shadowed_reads()?.paths().clone();
    paths.extend(shadowed.iter().map(|path| path.to_string()));
    Ok(paths.into_iter().collect())
}

fn as_strs(paths: &[String]) -> Vec<&str> {
    paths.iter().map(String::as_str).collect()
}

/// `base` with each of `overlay`'s counts added to its entry.
fn added(mut base: BTreeMap<String, u64>, overlay: BTreeMap<String, u64>) -> BTreeMap<String, u64> {
    for (key, count) in overlay {
        *base.entry(key).or_insert(0) += count;
    }
    base
}
