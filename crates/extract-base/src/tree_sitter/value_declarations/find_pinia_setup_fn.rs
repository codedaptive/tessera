//! Pinia setup stores require a bare defineStore call and a block-bodied function argument.

use ::tree_sitter::Node;

pub(crate) fn find_pinia_setup_fn<'t>(call: Node<'t>, source: &str) -> Option<Node<'t>> {
    let callee = call.child_by_field_name("function")?;
    if callee.kind() != "identifier" || &source[callee.byte_range()] != "defineStore" {
        return None;
    }
    let args = call.child_by_field_name("arguments")?;
    args.named_children(&mut args.walk()).find(|n| {
        matches!(n.kind(), "arrow_function" | "function_expression")
            && n.child_by_field_name("body")
                .is_some_and(|n| n.kind() == "statement_block")
    })
}
