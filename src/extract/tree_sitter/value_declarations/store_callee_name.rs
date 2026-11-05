//! Store entry points accept only plain or member callees, not arbitrary callable expressions.

use ::tree_sitter::Node;

pub(crate) fn store_callee_name<'a>(callee: Node, source: &'a str) -> &'a str {
    match callee.kind() {
        "identifier" => &source[callee.byte_range()],
        "member_expression" => {
            &source[callee
                .child_by_field_name("property")
                .unwrap_or(callee)
                .byte_range()]
        }
        _ => "",
    }
}
