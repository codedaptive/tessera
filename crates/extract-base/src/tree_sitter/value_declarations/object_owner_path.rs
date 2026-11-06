//! Only static identifier paths can own assigned objects; exports and prototypes are not namespaces.

use ::tree_sitter::Node;

pub(crate) fn object_owner_path(mut left: Node, source: &str) -> Option<Vec<String>> {
    let mut path = Vec::new();
    while left.kind() == "member_expression" {
        let key = left
            .child_by_field_name("property")
            .filter(|n| n.kind() == "property_identifier")?;
        path.push(source[key.byte_range()].to_string());
        left = left.child_by_field_name("object")?;
    }
    if left.kind() != "identifier" {
        return None;
    }
    let root = &source[left.byte_range()];
    if matches!(root, "module" | "exports") || path.iter().any(|n| n == "prototype") {
        return None;
    }
    path.push(root.to_string());
    path.reverse();
    Some(path)
}
