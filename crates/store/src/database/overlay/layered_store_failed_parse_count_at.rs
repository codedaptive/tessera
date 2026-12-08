//! `FailedParseCountAt for LayeredStore`: a stack's failed-parse and no-extractor files at given paths.

use super::failed_parse_count_at::FailedParseCountAt;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

/// The merged view, after the pin check (`shadowed_reads`): a path the overlay shadows (a record, a tombstone or a
/// stat path) answers from the overlay alone, any other from the base. Both counts are built this way.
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
}
