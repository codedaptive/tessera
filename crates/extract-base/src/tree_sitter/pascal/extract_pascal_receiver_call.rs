//! One paren'd call inside a Pascal receiver chain (the fork's extractPascalReceiverCall, tree-sitter.ts:9589-9595).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Does nothing: a receiver's call (`A(1)` in `X := A(1).B`) records no reference.
    pub(crate) fn extract_pascal_receiver_call(&mut self, _call: Node, _receiver_link: bool) {}
}
