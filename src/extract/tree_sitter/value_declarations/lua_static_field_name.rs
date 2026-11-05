//! Dynamic bracket keys cannot name Lua callables.

use ::tree_sitter::Node;

pub(crate) fn lua_static_field_name<'a>(node: Node, bracketed: bool, source: &'a str) -> &'a str {
    match node.kind() {
        "identifier" if !bracketed => source[node.byte_range()].trim(),
        "string" => node
            .named_children(&mut node.walk())
            .find(|n| n.kind() == "string_content")
            .map_or("", |n| source[n.byte_range()].trim()),
        _ => "",
    }
}
