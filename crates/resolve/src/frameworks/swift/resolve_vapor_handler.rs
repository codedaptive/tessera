//! Resolve an encoded Vapor handler without guessing across unrelated owners.

use super::named_handler::named_handler;
use super::one_owners_method::one_owners_method;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

pub(super) fn owner_of(node: &Node) -> String {
    node.qualified_name
        .rsplit_once("::")
        .map_or("", |(owner, _)| owner)
        .to_string()
}

pub(super) fn enclosing_type(
    file: &str,
    start: u32,
    end: u32,
    name: Option<&str>,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    ctx.get_nodes_in_file(file)
        .into_iter()
        .filter(|node| {
            matches!(
                node.kind,
                NodeKind::Class | NodeKind::Struct | NodeKind::Enum | NodeKind::Protocol
            ) && node.start_line <= start
                && node.end_line >= end
                && name.is_none_or(|name| node.name == name)
        })
        .max_by_key(|node| node.start_line)
}

fn bare_handler(
    method: &str,
    r: &UnresolvedRef,
    callables: &[Node],
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let Some(owner) = enclosing_type(&r.file_path, r.line, r.line, None, ctx) else {
        let functions: Vec<Node> = callables
            .iter()
            .filter(|node| node.kind == NodeKind::Function)
            .cloned()
            .collect();
        let same_file: Vec<Node> = functions
            .iter()
            .filter(|node| node.file_path == r.file_path)
            .cloned()
            .collect();
        if !same_file.is_empty() {
            return one_owners_method(&same_file, owner_of, ctx);
        }
        return (functions.len() == 1).then(|| functions[0].id.clone());
    };
    let own: Vec<Node> = callables
        .iter()
        .filter(|node| {
            node.file_path == r.file_path
                && node.start_line >= owner.start_line
                && node.end_line <= owner.end_line
        })
        .cloned()
        .collect();
    if !own.is_empty() {
        return one_owners_method(&own, owner_of, ctx);
    }
    named_handler(
        &owner.qualified_name.replace("::", "."),
        method,
        callables,
        ctx,
    )
}

pub(super) fn resolve_vapor_handler(
    type_path: Option<&str>,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let callables: Vec<Node> = ctx
        .get_nodes_by_name(method)
        .into_iter()
        .filter(|node| {
            matches!(node.kind, NodeKind::Method | NodeKind::Function)
                && node.language == Language::Swift
        })
        .collect();
    match type_path {
        Some(owner) => named_handler(owner, method, &callables, ctx),
        None => bare_handler(method, r, &callables, ctx),
    }
}
