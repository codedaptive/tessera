//! The hook context's `visitNode` (fork 4fdda779 src/extraction/tree-sitter.ts:2286): lets a language crate's
//! `LanguageHooks::visit_node` hook walk a child through the walker's full dispatch, the hook first and then the
//! declaration ladder.

use super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn visit_from_hook(&mut self, node: Node) {
        self.visit_node(node)
    }
}
