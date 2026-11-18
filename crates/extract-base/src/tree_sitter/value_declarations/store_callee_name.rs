//! Store entry points accept only plain or member callees, not arbitrary callable expressions.

use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

pub(crate) fn store_callee_name<'a>(callee: Node, source: WalkSource<'a>) -> &'a str {
    match callee.kind() {
        "identifier" => source.node_text(callee),
        "member_expression" => {
            source.node_text(callee
                .child_by_field_name("property")
                .unwrap_or(callee))
        }
        _ => "",
    }
}
