//! An implementation-only free Pascal routine as a function node (tree-sitter.ts:9283-9300).

use super::super::{ExtractorContext, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// A function node made from the routine's header, with the hooks' signature and visibility, indexed under
    /// `full_key` and, unless taken, `short_key`, so a later implementation of the same name finds it. Its ID, or
    /// `None` when no node was made.
    pub(crate) fn extract_pascal_free_routine(
        &mut self,
        header: Node,
        name: &str,
        full_key: String,
        short_key: String,
    ) -> Option<String> {
        let extra = NodeExtra {
            signature: self.pascal_signature(header),
            visibility: self.extractor.metadata().visibility_in(header, &self.walk_source()),
            ..NodeExtra::default()
        };
        let index = self.create_node(NodeKind::Function, name, header, extra)?;
        let id = self.result.nodes[index].id.clone();
        let methods = self.pascal_method_index();
        methods.insert(full_key, id.clone());
        methods.entry(short_key).or_insert_with(|| id.clone());
        Some(id)
    }
}
