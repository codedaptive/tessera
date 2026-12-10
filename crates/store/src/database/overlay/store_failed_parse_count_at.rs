//! `FailedParseCountAt for Store`: a full index's failed-parse, no-extractor and fallback-only files, and the last
//! two's by-extension maps, at given paths.

use std::collections::BTreeMap;

use super::failed_parse_count_at::FailedParseCountAt;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::counts::fallback_only_rows::fallback_only_rows;
use crate::database::counts::merge_extension_counts::merge_extension_counts;
use crate::database::counts::missing_symbols_count::missing_symbols_count;
use crate::database::counts::no_extractor_rows::no_extractor_rows;
use crate::database::counts::tally_by_extension::tally_by_extension;
use crate::database::query::text_in_chunks::text_in_chunks;

/// On an overlay write handle (`LayeredStore::into_store`), the stack's answer (`FailedParseCountAt for
/// LayeredStore`). Otherwise one query over `files` per `IN_CHUNK` paths (`text_in_chunks`), by the per-file rule
/// the matching whole uses: `Store::failed_parse_count`'s (`missing_symbols_count`), the no-extractor count's and
/// map's (`no_extractor_rows`) and the fallback-only count's and map's (`fallback_only_rows`); no paths run no query.
impl FailedParseCountAt for Store {
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.failed_parse_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += missing_symbols_count(self, Some(chunk))?;
        }
        Ok(count)
    }

    fn no_extractor_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.no_extractor_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += no_extractor_rows(self, Some(chunk))?.len();
        }
        Ok(count)
    }

    fn fallback_only_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.fallback_only_count_at(paths);
        }
        let mut count = 0;
        for chunk in text_in_chunks("files", "path", paths) {
            count += fallback_only_rows(self, Some(chunk))?.len();
        }
        Ok(count)
    }

    fn no_extractor_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.no_extractor_counts_by_extension_at(paths);
        }
        let mut counts = BTreeMap::new();
        for chunk in text_in_chunks("files", "path", paths) {
            merge_extension_counts(&mut counts, tally_by_extension(&no_extractor_rows(self, Some(chunk))?));
        }
        Ok(counts)
    }

    fn fallback_only_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.fallback_only_counts_by_extension_at(paths);
        }
        let mut counts = BTreeMap::new();
        for chunk in text_in_chunks("files", "path", paths) {
            merge_extension_counts(&mut counts, tally_by_extension(&fallback_only_rows(self, Some(chunk))?));
        }
        Ok(counts)
    }
}
