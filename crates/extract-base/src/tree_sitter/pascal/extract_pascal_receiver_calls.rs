//! The calls inside a Pascal receiver chain (the fork's extractPascalReceiverCalls, tree-sitter.ts:9549-9588).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Does nothing: the calls in a receiver (`A(1)` in `A(1).B.C`, `GetIndex(x)` in `List[GetIndex(x)].Free`)
    /// record no reference. `names` is the fork's flag for reading a paren-less link there as a name.
    pub(crate) fn extract_pascal_receiver_calls(&mut self, _node: Option<Node>, _names: bool) {}
}
