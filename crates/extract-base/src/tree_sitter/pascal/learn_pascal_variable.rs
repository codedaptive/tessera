//! The names a Pascal body assigns to, learned as variables (the fork's learnPascalVariable, tree-sitter.ts:9875-9901).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Does nothing: no name is learned as a variable, and `self.pascal.assigned` stays as it is.
    pub(crate) fn learn_pascal_variable(&mut self, _node: Node) {}
}
