//! The object literal a declaration owns, gated per file (f2b04c92 tree-sitter.ts:3347-3378). Files flagged by
//! the shared generated-path or minified-content detectors cannot own these members, avoiding bundle symbol noise.

use super::{owned_object, ExtractorContext};
use ::shared::is_generated_file;
use ::shared::is_minified_content;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn owned_object_value<'t>(&self, value: Node<'t>) -> Option<Node<'t>> {
        let owns = *self.owns_objects.get_or_init(|| {
            !is_generated_file(self.file_path) && !is_minified_content(self.file_path, self.source)
        });
        owns.then(|| owned_object(value, self.extractor.language()))
            .flatten()
    }
}
