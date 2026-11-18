//! The signature a Pascal routine node takes from its header (the fork's `getSignature(declProc, signatureSource)`).

use super::super::{ExtractorContext, WalkSource};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The hooks' signature of `header`, read from the source as written when the extractor asks for it (the
    /// pre-parse may have blanked text the signature shows), else from the parsed source.
    pub(crate) fn pascal_signature(&self, header: Node) -> Option<String> {
        let text = if self.extractor.options().signature_as_written { self.source_as_written } else { self.source };
        // The parsed layer fits the as-written text too: pre_parse keeps byte offsets.
        self.extractor.metadata().signature(header, &WalkSource { text, layer: self.layer })
    }
}
