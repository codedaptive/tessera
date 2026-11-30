//! A Pascal paren'd call (tree-sitter.ts:9460-9548).

use super::super::ExtractorContext;
use super::pascal_named_child;
use ::shared::EdgeKind;
use ::source_files::pascal::is_pascal_system_name;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// A calls reference from the current scope, named `Name`, or through an `exprDot` as `pascal_dotted_callee`
    /// names it. Not recorded: a `receiver_link` (a link inside another call's receiver chain) that only its bare
    /// method name would name, and a bare system name in a `with` body, which may be the `with` object's member. The
    /// calls in the callee's receiver and in the arguments follow.
    pub(crate) fn extract_pascal_call(&mut self, node: Node, receiver_link: bool) {
        if self.node_stack.is_empty() {
            return;
        }
        let Some(callee) = node.named_child(0) else {
            return;
        };
        let name = match callee.kind() {
            "exprDot" => self.pascal_dotted_callee(callee, node),
            "identifier" => self.walk_source().node_text(callee).to_string(),
            _ => String::new(),
        };
        let vague_link = receiver_link && callee.kind() == "exprDot" && !name.contains('.');
        let with_member =
            self.pascal.with_depth > 0 && callee.kind() == "identifier" && is_pascal_system_name(&name.to_lowercase());
        if !name.is_empty() && !vague_link && !with_member {
            self.add_ref(name, EdgeKind::Calls, node);
        }
        match callee.kind() {
            "exprDot" => self.extract_pascal_receiver_calls(callee.named_child(0), true),
            "identifier" => {}
            _ => self.extract_pascal_receiver_calls(Some(callee), true),
        }
        if let Some(args) = pascal_named_child(node, "exprArgs") {
            self.visit_pascal_block(args, false);
        }
    }
}
