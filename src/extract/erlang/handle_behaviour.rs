//! A behaviour attribute implements the named callback contract from the current module namespace.

use super::atom_text;
use crate::extract::tree_sitter::ExtractorContext;
use crate::shared::EdgeKind;
use ::tree_sitter::Node;

pub(crate) fn handle_behaviour(node: Node, ctx: &mut ExtractorContext) {
    if let Some(name) = node.child_by_field_name("name") {
        ctx.add_ref(atom_text(name, ctx.source), EdgeKind::Implements, node);
    }
}
