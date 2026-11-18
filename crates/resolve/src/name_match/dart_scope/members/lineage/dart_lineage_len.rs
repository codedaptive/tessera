//! `DartLineage::len`.

use super::dart_lineage::DartLineage;

impl DartLineage {
    /// How many types the lineage holds, the type itself included.
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }
}
