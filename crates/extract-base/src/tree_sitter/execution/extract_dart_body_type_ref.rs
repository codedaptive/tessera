//! A type a Dart body names is the function's dependency (f2b04c92 tree-sitter.ts:7614-7631, #2327).

use super::super::ExtractorContext;
use super::{dart_misparsed_generic_call, is_dart_type_name};
use ::shared::EdgeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// A local's declared type, a generic argument (`context.read<Report>()`, and `ref.read<Report>(p)` when the
    /// grammar read that call as comparisons), a cast or a type test: a `references` ref where the type is written.
    pub(crate) fn extract_dart_body_type_ref(&mut self, node: Node) {
        let type_node = match node.kind() {
            "type_identifier" => Some(node),
            "relational_operator" => dart_misparsed_generic_call(node, &self.walk_source()).map(|(_, type_name)| type_name),
            _ => None,
        };
        let Some(type_node) = type_node.filter(|t| is_dart_type_name(*t, &self.walk_source())) else {
            return;
        };
        if self.node_stack.last().is_some_and(|id| !id.is_empty()) {
            self.add_ref(
                self.walk_source().node_text(type_node).to_string(),
                EdgeKind::References,
                type_node,
            );
        }
    }
}
