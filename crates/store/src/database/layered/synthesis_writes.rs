//! `SynthesisWrites`: replacing the synthesized edges and the files synthesis read.

use ::shared::Edge;

use crate::database::base::store_error::StoreError;
use crate::database::synthesis::SynthesisReplaceReport;

/// The synthesis write a writer makes. On a single layer it answers as the `Store` method of the same name.
pub trait SynthesisWrites {
    fn replace_synthesized_edges(
        &self,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, StoreError>;
}
