//! Stored Swift let/var declarations bind the first simple identifier; computed properties do not.

use super::super::{docstring_for, swift_property_info, ExtractorContext, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_swift_variable(&mut self, node: Node) {
        let (name, is_let, computed) = swift_property_info(node, &self.walk_source());
        if computed { return; }
        let Some(name) = name else { return; };
        self.create_node(if is_let { NodeKind::Constant } else { NodeKind::Variable }, &self.walk_source().node_text(name).to_string(), node, NodeExtra {
            docstring: docstring_for(node, self),
            is_exported: Some(self.extractor.metadata().is_exported(node, &self.walk_source()).unwrap_or(false)),
            ..Default::default()
        });
    }
}
