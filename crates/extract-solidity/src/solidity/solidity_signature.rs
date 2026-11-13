//! Callable signatures (fork solidity.ts:94-123). The grammar puts each `parameter` directly under the callable,
//! with no `parameters` field, so the list is rebuilt from those children: `(<params>)` then visibility, state
//! mutability and return type, each when present, space-joined.

use ::tree_sitter::Node;

pub(crate) fn solidity_signature(node: Node, source: &str) -> String {
    let mut params = Vec::new();
    let (mut returns, mut visibility, mut mutability) = (None, None, None);
    for i in 0..node.named_child_count() {
        let Some(child) = node.named_child(i) else {
            continue;
        };
        let field = u32::try_from(i)
            .ok()
            .and_then(|i| node.field_name_for_named_child(i));
        match child.kind() {
            "parameter" if field != Some("return_type") => params.push(&source[child.byte_range()]),
            kind if kind == "return_type_definition" || field == Some("return_type") => returns = Some(child),
            "visibility" => visibility = Some(child),
            "state_mutability" => mutability = Some(child),
            _ => {}
        }
    }
    let mut parts = vec![format!("({})", params.join(", "))];
    parts.extend(
        [visibility, mutability, returns]
            .into_iter()
            .flatten()
            .map(|part| source[part.byte_range()].to_string()),
    );
    parts.join(" ")
}
