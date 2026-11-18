//! A class-like body in a file walked in brace scopes (f2b04c92 tree-sitter.ts:1537-1556).

use crate::tree_sitter::ExtractedNodeIndex;
use crate::tree_sitter::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The node ends at the `}` that closes its body, not where error recovery ended it, and the body is opened
    /// as a class scope for `visit_in_cpp_brace_scope`. No-op outside brace scopes or for an unmatched brace.
    pub(crate) fn open_cpp_body_scope(&mut self, index: ExtractedNodeIndex, body: Option<Node>) {
        let (Some(state), Some(body)) = (self.cpp_brace.as_mut(), body) else {
            return;
        };
        let open = state.utf16_at.get(self.layer.start_byte(body)).copied().unwrap_or_default();
        let Some(&close) = state.scopes.closes.get(&open) else {
            return;
        };
        let node = &mut self.result.nodes[index];
        (node.end_line, node.end_column) = state.scopes.position_of(close + 1);
        if state.class_scopes.add(open, close, node.id.clone()) {
            state.class_scope_ids.insert(node.id.clone());
        }
    }
}
