//! Constructor references attach to the current stack scope, positioned on the construction.

use super::{super::ExtractorContext, instantiation_target};
use ::shared::EdgeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn extract_instantiation(&mut self, node: Node) {
        if let Some((name, _)) = instantiation_target(node, &self.walk_source(), self.extractor.language())
        {
            self.add_ref(name, EdgeKind::Instantiates, node);
        }
    }
}
