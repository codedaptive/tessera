//! A statement-level Pascal `exprDot` as a call (the fork's extractPascalParenlessCall, tree-sitter.ts:9596-9663).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Does nothing: a paren-less call (`Obj.Free;`) records no reference.
    pub(crate) fn extract_pascal_parenless_call(&mut self, _node: Node) {}
}
