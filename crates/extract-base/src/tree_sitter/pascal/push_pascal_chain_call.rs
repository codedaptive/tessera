//! A Pascal call chain typed link by link (the fork's pushPascalChainCall, tree-sitter.ts:9664-9697).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Does nothing: a chain such as `FPanel.Series.Clear(1)` records no reference. `mode` is the fork's `call` (a
    /// paren-less statement) or `args` (a paren'd call), and `at` the node the reference stands at.
    pub(crate) fn push_pascal_chain_call(&mut self, _callee: Node, _mode: &str, _at: Node) {}
}
