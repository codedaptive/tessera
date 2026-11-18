//! Rust trait edges and method ownership share the AST-scoped implementing-type lookup.

use super::super::ExtractorContext;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Records the trait's full text from the implementing type resolved through lexical/module scopes and uses.
    /// Inherent impls have no trait and record nothing; unresolved or not-yet-extracted types record nothing.
    /// See find_type_in_scope for the fork's path rules and their deliberate limits.
    pub(crate) fn extract_rust_impl_item(&mut self, node: Node) {
        let Some(trait_node) = node.child_by_field_name("trait") else {
            return;
        };
        let Some(type_id) = self.find_type_in_scope(node) else {
            return;
        };
        let (line, column) =
            self.position(self.layer.start_position(trait_node).row, self.layer.start_byte(trait_node));
        self.result
            .unresolved_references
            .push(crate::markup::bare_ref(
                &type_id,
                self.walk_source().node_text(trait_node).to_string(),
                EdgeKind::Implements,
                line,
                column,
            ));
    }
}
