//! Erlang-specific call/reference spelling; the common body walker still descends into every call's arguments.

use super::{atom_text, erlang_fun_reference, erlang_static_call, ErlangState};
use crate::extract::tree_sitter::ExtractorContext;
use crate::shared::EdgeKind;
use ::tree_sitter::Node;

pub(crate) fn erlang_call(node: Node, ctx: &mut ExtractorContext, state: &ErlangState) {
    match node.kind() {
        "call" => erlang_static_call(node, ctx, state),
        "internal_fun" | "external_fun" => erlang_fun_reference(node, ctx),
        "macro_call_expr" => {
            let Some(name) = node.child_by_field_name("name") else {
                return;
            };
            let name = &ctx.source[name.byte_range()];
            // Compiler macros have no -define constant for a reference to link to.
            if [
                "MODULE",
                "MODULE_STRING",
                "FILE",
                "LINE",
                "MACHINE",
                "FUNCTION_NAME",
                "FUNCTION_ARITY",
                "OTP_RELEASE",
                "FEATURE_AVAILABLE",
                "FEATURE_ENABLED",
            ]
            .contains(&name)
            {
                return;
            }
            ctx.add_ref(
                name.to_string(),
                if node.child_by_field_name("args").is_some() {
                    EdgeKind::Calls
                } else {
                    EdgeKind::References
                },
                node,
            );
        }
        _ => {
            let record = node
                .child_by_field_name("name")
                .filter(|n| n.kind() == "record_name")
                .and_then(|n| n.child_by_field_name("name"))
                .filter(|n| n.kind() == "atom");
            if let Some(record) = record {
                ctx.add_ref(atom_text(record, ctx.source), EdgeKind::References, node);
            }
        }
    }
}
