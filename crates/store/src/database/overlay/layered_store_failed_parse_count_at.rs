//! `FailedParseCountAt for LayeredStore`: a stack's failed-parse, no-extractor and fallback-only files, and the last
//! two's by-extension maps, at given paths.

use std::collections::BTreeMap;

use super::failed_parse_count_at::FailedParseCountAt;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::counts::merge_extension_counts::merge_extension_counts;

/// The merged view, after the pin check (`shadowed_reads`): a path the overlay shadows (a record, a tombstone or a
/// stat path) answers from the overlay alone, any other from the base. Every count and map is built this way.
impl FailedParseCountAt for LayeredStore {
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        let shadow = self.shadowed_reads()?;
        let unshadowed: Vec<&str> = paths.iter().copied().filter(|path| !shadow.hides_path(path)).collect();
        Ok(self.base.failed_parse_count_at(&unshadowed)? + self.overlay.failed_parse_count_at(paths)?)
    }

    fn no_extractor_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        let shadow = self.shadowed_reads()?;
        let unshadowed: Vec<&str> = paths.iter().copied().filter(|path| !shadow.hides_path(path)).collect();
        Ok(self.base.no_extractor_count_at(&unshadowed)? + self.overlay.no_extractor_count_at(paths)?)
    }

    fn fallback_only_count_at(&self, paths: &[&str]) -> Result<usize, StoreError> {
        let shadow = self.shadowed_reads()?;
        let unshadowed: Vec<&str> = paths.iter().copied().filter(|path| !shadow.hides_path(path)).collect();
        Ok(self.base.fallback_only_count_at(&unshadowed)? + self.overlay.fallback_only_count_at(paths)?)
    }

    fn no_extractor_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let unshadowed: Vec<&str> = paths.iter().copied().filter(|path| !shadow.hides_path(path)).collect();
        let mut counts = self.base.no_extractor_counts_by_extension_at(&unshadowed)?;
        merge_extension_counts(&mut counts, self.overlay.no_extractor_counts_by_extension_at(paths)?);
        Ok(counts)
    }

    fn fallback_only_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let unshadowed: Vec<&str> = paths.iter().copied().filter(|path| !shadow.hides_path(path)).collect();
        let mut counts = self.base.fallback_only_counts_by_extension_at(&unshadowed)?;
        merge_extension_counts(&mut counts, self.overlay.fallback_only_counts_by_extension_at(paths)?);
        Ok(counts)
    }
}
