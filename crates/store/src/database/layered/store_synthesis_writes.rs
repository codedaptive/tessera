//! `SynthesisWrites for Store`: the synthesis write on a single layer.

use ::shared::Edge;

use super::synthesis_writes::SynthesisWrites;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::synthesis::SynthesisReplaceReport;

/// The method calls the inherent method of the same name.
impl SynthesisWrites for Store {
    fn replace_synthesized_edges(
        &self,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, StoreError> {
        Store::replace_synthesized_edges(self, edges, input_files)
    }
}
