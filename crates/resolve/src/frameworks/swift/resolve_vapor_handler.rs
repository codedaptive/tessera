//! Resolve an encoded Vapor handler without guessing across unrelated owners.

use super::one_owners_method::one_owners_method;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn owner_of(node: &Node) -> String {
    node.qualified_name
        .rsplit_once("::")
        .map_or("", |(owner, _)| owner)
        .to_string()
}

fn enclosing_type(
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

fn in_extension(
    node: &Node,
    tail: &str,
    declared: &regex::Regex,
    ctx: &dyn ResolutionContext,
) -> bool {
    if owner_of(node) != tail {
        return false;
    }
    let Some(owner) = enclosing_type(
        &node.file_path,
        node.start_line,
        node.end_line,
        Some(tail),
        ctx,
    ) else {
        return false;
    };
    let head = ctx
        .read_file(&node.file_path)
        .unwrap_or_default()
        .lines()
        .skip(usize::try_from(owner.start_line.saturating_sub(1)).unwrap_or_default())
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    declared.is_match(&head)
}

fn named_handler(
    type_path: &str,
    _method: &str,
    callables: &[Node],
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let full = type_path.replace('.', "::");
    let exact: Vec<Node> = callables
        .iter()
        .filter(|node| owner_of(node) == full)
        .cloned()
        .collect();
    if !exact.is_empty() {
        return one_owners_method(&exact, owner_of, ctx);
    }
    let nested: Vec<Node> = callables
        .iter()
        .filter(|node| owner_of(node).ends_with(&format!("::{full}")))
        .cloned()
        .collect();
    if !nested.is_empty() {
        return one_owners_method(&nested, owner_of, ctx);
    }
    let tail = type_path.rsplit('.').next()?;
    // Dotted extension nodes may expose only the tail owner; inspect the declaration to recover the full path.
    if type_path.contains('.') {
        let declared = crate::cached_regex::cached_regex(&format!(
            r"(?-u:\b)extension\s+{}(?-u:\b)",
            type_path
                .split('.')
                .map(regex::escape)
                .collect::<Vec<_>>()
                .join(r"\s*\.\s*")
        ))?;
        let extensions: Vec<Node> = callables
            .iter()
            .filter(|node| in_extension(node, tail, &declared, ctx))
            .cloned()
            .collect();
        return one_owners_method(&extensions, owner_of, ctx);
    }
    let candidates: Vec<Node> = callables
        .iter()
        .filter(|node| owner_of(node).ends_with(&format!("::{tail}")))
        .cloned()
        .collect();
    one_owners_method(&candidates, owner_of, ctx)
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
