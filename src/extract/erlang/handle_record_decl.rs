//! Record fields are direct children; their types and defaults are consumed, not walked as executable calls.

use super::{atom_text, collapsed_text};
use crate::extract::tree_sitter::{ExtractorContext, NodeExtra};
use crate::shared::NodeKind;
use ::tree_sitter::Node;

pub(crate) fn handle_record_decl(node: Node, ctx: &mut ExtractorContext) {
    let Some(name) = node.child_by_field_name("name") else {
        return;
    };
    let extra = NodeExtra {
        docstring: crate::docstring::preceding_docstring(node, ctx.source),
        signature: Some(collapsed_text(&ctx.source[node.byte_range()], 300)),
        ..NodeExtra::default()
    };
    let Some(index) = ctx.create_node(NodeKind::Struct, &atom_text(name, ctx.source), node, extra)
    else {
        return;
    };
    ctx.push_scope(ctx.result.nodes[index].id.clone());
    let mut cursor = node.walk();
    for field in node
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "record_field")
    {
        if let Some(name) = field.child_by_field_name("name") {
            ctx.create_node(
                NodeKind::Field,
                &atom_text(name, ctx.source),
                field,
                NodeExtra::default(),
            );
        }
    }
    ctx.pop_scope();
}
