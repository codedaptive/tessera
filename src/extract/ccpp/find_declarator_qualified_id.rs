//! The function name's `qualified_identifier` inside a declarator, breadth first, never inside the parameters or the
//! clauses after them: `const std::string&` names no function (c-cpp.ts `findDeclaratorQualifiedId` at 4fdda779).

use ::tree_sitter::Node;
use std::collections::VecDeque;

/// The parts of a function declarator that hold types or expressions, never its name.
const DECLARATOR_NON_NAME_PARTS: [&str; 5] =
    ["parameter_list", "trailing_return_type", "noexcept", "throw_specifier", "requires_clause"];

pub(super) fn find_declarator_qualified_id(declarator: Node) -> Option<Node> {
    let mut queue = VecDeque::from([declarator]);
    while let Some(current) = queue.pop_front() {
        if current.kind() == "qualified_identifier" {
            return Some(current);
        }
        queue.extend(
            current
                .named_children(&mut current.walk())
                .filter(|child| !DECLARATOR_NON_NAME_PARTS.contains(&child.kind())),
        );
    }
    None
}
