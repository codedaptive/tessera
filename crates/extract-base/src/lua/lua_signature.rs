//! getSignature, fork 4fdda779 languages/lua.ts:86-89.

use ::tree_sitter::Node;

/// The text of `node`'s `parameters` field, parentheses included; None when it has none.
pub(crate) fn lua_signature(node: Node, source: &str) -> Option<String> {
    node.child_by_field_name("parameters").map(|params| source[params.byte_range()].to_string())
}
