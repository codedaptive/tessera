//! The calls inside a Pascal receiver chain (the fork's extractPascalReceiverCalls, tree-sitter.ts:9549-9588).

use super::super::ExtractorContext;
use super::pascal_named_child;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The calls in the receiver of a call or member access, which the outer reference doesn't cover: `A(1)` in
    /// `A(1).B.C`, `GetIndex(x)` in `List[GetIndex(x)].Free`, the call and its arguments' calls in
    /// `MD5FileSized(TMeta.ExtendedPath(APath)).IsSame(AKey)`. A paren'd call there is a call like any other (a
    /// typecast such as `TButton(Sender)` too, which resolution tells apart). With `names`, a paren-less link (`B` in
    /// `A.B.C`, `GetList` in `GetList.Count`) is read for its value, which a function gives: it is a paren-less name.
    /// A generic type's receiver (`TList<Integer>.Create`) names a type, not a value.
    pub(crate) fn extract_pascal_receiver_calls(&mut self, node: Option<Node>, names: bool) {
        let Some(node) = node else {
            return;
        };
        match node.kind() {
            "identifier" if names => self.extract_pascal_parenless_name(node, None),
            "identifier" => {}
            "exprCall" => self.extract_pascal_receiver_call(node, true),
            "exprDot" => {
                if names {
                    self.extract_pascal_parenless_name(node, None);
                }
                self.extract_pascal_receiver_calls(node.named_child(0), names);
            }
            "exprTpl" => self.extract_pascal_receiver_calls(node.named_child(0), false),
            "exprSubscript" => {
                self.extract_pascal_receiver_calls(node.named_child(0), names);
                if let Some(index) = pascal_named_child(node, "exprArgs") {
                    self.visit_pascal_block(index, false);
                }
            }
            _ => self.visit_pascal_block(node, false),
        }
    }
}
