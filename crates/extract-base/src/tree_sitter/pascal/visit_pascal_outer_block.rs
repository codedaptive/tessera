//! A Pascal block, `initialization` or `finalization` the dispatch reaches (tree-sitter.ts:9078-9092).

use super::super::ExtractorContext;
use super::PascalScope;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Outside a routine (a program's main block, `initialization`, `finalization`) the names in the block are the
    /// unit's: the walk opens a scope that declares only `Result` for it. A `blockTr` may also hold declarations,
    /// which are visited as declarations.
    pub(crate) fn visit_pascal_outer_block(&mut self, node: Node) {
        let outside = self.pascal.scopes.is_empty();
        if outside {
            self.pascal.scopes.push(PascalScope {
                locals: [("result".to_string(), None)].into(),
                ..PascalScope::default()
            });
        }
        self.visit_pascal_block(node, node.kind() == "blockTr");
        if outside {
            self.pascal.scopes.pop();
        }
    }
}
