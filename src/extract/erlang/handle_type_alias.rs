//! Erlang type expressions are syntax-only and must not mint calls to their type constructors.

use super::{atom_text, collapsed_text};
use crate::extract::tree_sitter::{ExtractorContext, NodeExtra};
use crate::shared::NodeKind;
use ::tree_sitter::Node;

pub(crate) fn handle_type_alias(node: Node, ctx: &mut ExtractorContext) {
    let name = node
        .child_by_field_name("name")
        .and_then(|n| n.child_by_field_name("name"));
    if let Some(name) = name {
        ctx.create_node(
            NodeKind::TypeAlias,
            &atom_text(name, ctx.source),
            node,
            NodeExtra {
                signature: Some(collapsed_text(&ctx.source[node.byte_range()], 200)),
                ..NodeExtra::default()
            },
        );
    }
}
