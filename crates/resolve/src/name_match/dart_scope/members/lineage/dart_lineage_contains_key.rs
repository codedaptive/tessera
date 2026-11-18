//! `DartLineage::contains_key`.

use super::dart_lineage::DartLineage;

impl DartLineage {
    /// Whether the lineage holds `name`.
    pub(crate) fn contains_key(&self, name: &str) -> bool {
        self.get(name).is_some()
    }
}
