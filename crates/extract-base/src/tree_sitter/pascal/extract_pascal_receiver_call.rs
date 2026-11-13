//! One paren'd call inside a Pascal receiver chain (the fork's extractPascalReceiverCall, tree-sitter.ts:9589-9595).

use super::super::ExtractorContext;
use super::pascal_named_child;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The call read as any call is (`receiver_link`: a link inside another call's receiver chain), then its
    /// arguments' routine values captured.
    pub(crate) fn extract_pascal_receiver_call(&mut self, call: Node, receiver_link: bool) {
        self.extract_pascal_call(call, receiver_link);
        if let Some(args) = pascal_named_child(call, "exprArgs") {
            self.capture_fn_refs(args);
        }
    }
}
