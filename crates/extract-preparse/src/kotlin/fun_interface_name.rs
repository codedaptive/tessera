//! The interface name of a `fun interface` misparse (kotlin.ts:377-406 at 4fdda779). In a misparsed
//! `function_declaration` the direct `simple_identifier` is the method's name, so an `ERROR` child's comes first.

use ::tree_sitter::Node;

pub(super) fn fun_interface_name<'s>(node: Node, source: &'s str) -> Option<&'s str> {
    let from_error = (node.kind() == "function_declaration")
        .then(|| {
            node.children(&mut node.walk())
                .filter(|child| child.kind() == "ERROR")
                .find_map(first_identifier)
        })
        .flatten();
    from_error
        .or_else(|| first_identifier(node))
        .map(|id| &source[id.byte_range()])
}

fn first_identifier(node: Node) -> Option<Node> {
    node.children(&mut node.walk()).find(|child| child.kind() == "simple_identifier")
}
