//! A Kotlin infix call is a call of the infix function in the middle (f2b04c92 tree-sitter.ts:5283-5306).

use super::super::ExtractorContext;
use super::is_literal_receiver;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// `Users.id eq id1`, `a to b`, `x shouldBe y`: `receiver.fn` when the left operand is a plain name, as
    /// `receiver.fn(arg)` would be, else the bare name; a literal left operand calls a builtin and emits nothing.
    pub(crate) fn extract_kotlin_infix_call(&mut self, node: Node) {
        if self.node_stack.last().is_none_or(|id| id.is_empty()) || node.named_child_count() != 3 {
            return;
        }
        let (Some(lhs), Some(function)) = (node.named_child(0), node.named_child(1)) else {
            return;
        };
        if function.kind() != "simple_identifier" || is_literal_receiver(lhs.kind()) {
            return;
        }
        let name = self.walk_source().node_text(function);
        let receiver = match lhs.kind() {
            "simple_identifier" => self.walk_source().node_text(lhs),
            _ => "",
        };
        let callee = match receiver {
            "" | "this" | "super" => name.to_string(),
            _ => format!("{receiver}.{name}"),
        };
        self.add_ref(callee, EdgeKind::Calls, node);
    }
}
