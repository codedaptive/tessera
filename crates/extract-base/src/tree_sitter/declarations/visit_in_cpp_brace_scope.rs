//! Walking a node of an error-recovered C++ file in the scopes its source braces put it in
//! (f2b04c92 tree-sitter.ts:1517-1535).

use crate::tree_sitter::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Error recovery can close a scope at the wrong `}` or run one past its own, so the rest of a class parses
    /// as declarations of the namespace around it. The braces' namespaces apply everywhere; the braces' classes
    /// replace the stack only at declaration level, where nothing but class scopes sits above the file node, so
    /// inside a function the walk's own stack stands. `dispatch` is the walk of `node` itself.
    pub(crate) fn visit_in_cpp_brace_scope(&mut self, node: Node, dispatch: impl FnOnce(&mut Self)) {
        let Some(state) = self.cpp_brace.as_ref() else {
            dispatch(self);
            return;
        };
        let at = state.utf16_at.get(self.layer.start_byte(node)).copied().unwrap_or_default();
        let namespaces = std::mem::replace(&mut self.namespace_prefix, state.scopes.namespaces_at(at));
        let mut base = self.node_stack.len();
        while base > 1 && state.class_scope_ids.contains(&self.node_stack[base - 1]) {
            base -= 1;
        }
        let mut walked = None;
        if base == 1 {
            let classes = state.class_scopes.at(at);
            if classes[..] != self.node_stack[base..] {
                walked = Some(self.node_stack.split_off(base));
                self.node_stack.extend(classes);
            }
        }
        dispatch(self);
        if let Some(walked) = walked {
            self.node_stack.truncate(base);
            self.node_stack.extend(walked);
        }
        self.namespace_prefix = namespaces;
    }
}
