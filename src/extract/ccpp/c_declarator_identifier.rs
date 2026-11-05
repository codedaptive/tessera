//! The identifier a C declarator declares, through `init_declarator`, pointer, array and parenthesized wrappers
//! (c-cpp.ts `cDeclaratorIdentifier` at 4fdda779). A `function_declarator` is a prototype or a function pointer: none.

use ::tree_sitter::Node;

/// Inspect at most twelve nodes, matching the fork's bound on declarator traversal.
const MAX_WRAPPERS: usize = 12;

pub(super) fn c_declarator_identifier(node: Node) -> Option<Node> {
    let mut current = node;
    for _ in 0..MAX_WRAPPERS {
        match current.kind() {
            "identifier" => return Some(current),
            "init_declarator" | "pointer_declarator" | "array_declarator" | "parenthesized_declarator" => {
                current = current.child_by_field_name("declarator")?;
            }
            _ => return None,
        }
    }
    None
}
