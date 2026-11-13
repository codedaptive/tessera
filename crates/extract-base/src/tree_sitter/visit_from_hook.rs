//! The main declaration visitor, opened to language hooks that walk a child themselves.

use super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Visits `node` through the declaration dispatcher (the custom hook, then the declaration ladder), as the
    /// fork's `ctx.visitNode` does: tree-sitter.ts:2286 binds it to `visitNode` (tree-sitter.ts:1539). For a hook
    /// that handles a node and walks only some of its children.
    pub fn visit_from_hook(&mut self, node: Node) {
        self.visit_node(node)
    }
}
