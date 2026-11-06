//! Metadata defaults differ by semantic kind: absent flags never become false on every symbol.

use super::{docstring_for, ExtractorContext, NodeExtra};
use crate::shared::NodeKind;
use ::tree_sitter::Node;

pub(crate) fn symbol_metadata(node: Node, kind: NodeKind, ctx: &ExtractorContext) -> NodeExtra {
    let hooks = ctx.extractor.metadata();
    let callable = matches!(kind, NodeKind::Function | NodeKind::Method);
    let member = matches!(kind, NodeKind::Property | NodeKind::Field);
    let variable = matches!(kind, NodeKind::Constant | NodeKind::Variable);
    let source = if ctx.extractor.options().signature_as_written {
        ctx.source_as_written
    } else {
        ctx.source
    };
    NodeExtra {
        docstring: docstring_for(node, ctx),
        signature: if callable {
            hooks.signature(node, source)
        } else {
            None
        },
        visibility: if matches!(kind, NodeKind::Interface | NodeKind::TypeAlias) {
            None
        } else {
            hooks.visibility(node)
        },
        is_exported: match kind {
            NodeKind::Method if !ctx.extractor.options().methods_are_top_level => None,
            NodeKind::Field | NodeKind::Property => None,
            _ if variable => Some(hooks.is_exported(node, ctx.source).unwrap_or(false)),
            _ => hooks.is_exported(node, ctx.source),
        },
        is_async: if callable { hooks.is_async(node) } else { None },
        is_static: if member {
            Some(hooks.is_static(node).unwrap_or(false))
        } else if callable {
            hooks.is_static(node)
        } else {
            None
        },
        is_abstract: if kind == NodeKind::Method && hooks.is_abstract(node) {
            Some(true)
        } else {
            None
        },
        return_type: if callable {
            hooks.return_type(node, ctx.source)
        } else {
            None
        },
        decorators: hooks.decorators(node, ctx.source),
        type_parameters: hooks.type_parameters(node, ctx.source),
        ..NodeExtra::default()
    }
}
