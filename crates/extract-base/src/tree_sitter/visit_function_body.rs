//! The executable-code visitor: calls, constructions, reads and nested named symbols keep their owner
//! (f2b04c92 tree-sitter.ts visitFunctionBody 7461-7745).

use super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Walks `body` under the caller-selected scope; `_function_id` documents the owner and pushes nothing. This is
    /// not the declaration dispatcher: it never calls the custom `visit_node` hook, and plain locals, aliases and
    /// fields mint no node.
    pub(crate) fn visit_function_body(&mut self, body: Node, _function_id: &str) {
        self.visit_body_node(body, None);
    }
}
