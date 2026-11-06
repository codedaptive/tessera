//! Only static object keys can name owned functions; computed members stay with the owner.
//! Returns the function and the key that names it (f2b04c92 tree-sitter.ts:3358-3367).

use ::tree_sitter::Node;

pub(crate) fn owned_member(member: Node) -> Option<(Node, Node)> {
    let (key, function) = match member.kind() {
        "method_definition" => (member.child_by_field_name("name")?, member),
        "pair" => {
            let function = member.child_by_field_name("value")?;
            if !matches!(
                function.kind(),
                "arrow_function" | "function_expression" | "generator_function"
            ) {
                return None;
            }
            (member.child_by_field_name("key")?, function)
        }
        _ => return None,
    };
    matches!(key.kind(), "property_identifier" | "string" | "number").then_some((function, key))
}
