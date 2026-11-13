//! `match_by_qualified_name`: resolve a `Scope::name` or `scope.name` reference by qualified name.

pub(crate) mod erlang;

use super::ends_at_scope_boundary::ends_at_scope_boundary;
use super::prefer_call_site_file::prefer_call_site_file;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use erlang::match_erlang_qualified;

/// A `calls` reference never resolves to a yaml or properties config key that shares the written name
/// (`service.process()` against the key `service.process`, fork #1180).
fn keep_for_ref(nodes: Vec<Node>, r: &UnresolvedRef) -> Vec<Node> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return nodes;
    }
    let is_config = |n: &Node| {
        n.kind == NodeKind::Constant && matches!(n.language, Language::Yaml | Language::Properties)
    };
    nodes.into_iter().filter(|n| !is_config(n)).collect()
}

fn resolved(r: &UnresolvedRef, node: &Node, confidence: f64) -> ResolvedRef {
    ResolvedRef::new(r, &node.id, confidence, ResolvedBy::QualifiedName)
}

/// Resolves a name containing `::` or `.` (fork `matchByQualifiedName`, without the C/C++ and C# rules). An exact
/// qualified-name hit gets 0.95: the only one, or the call site's own file among several. A qualified Erlang name
/// that missed it is answered by `match_erlang_qualified` alone (fork name-matcher.ts:15296-15323). Otherwise nodes
/// named like the last segment whose qualified name ends at a scope boundary with the written name win with 0.85,
/// those of the reference's own language family first and the call site's own file first among them.
pub fn match_by_qualified_name(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let name = r.reference_name.as_str();
    if !name.contains("::") && !name.contains('.') {
        return None;
    }
    let exact = keep_for_ref(ctx.get_nodes_by_qualified_name(name), r);
    if let [only] = exact.as_slice() {
        return Some(resolved(r, only, 0.95));
    }
    if exact.len() > 1 {
        let ordered = prefer_call_site_file(exact, &r.file_path);
        if ordered[0].file_path == r.file_path {
            return Some(resolved(r, &ordered[0], 0.95));
        }
    }
    if r.language == Language::Erlang {
        if let Some((_, base)) = name.rsplit_once("::") {
            return match_erlang_qualified(r, keep_for_ref(ctx.get_nodes_by_name(base), r));
        }
    }
    let last = name.rsplit([':', '.']).next().filter(|s| !s.is_empty())?;
    let partial: Vec<Node> = keep_for_ref(ctx.get_nodes_by_name(last), r)
        .into_iter()
        .filter(|n| ends_at_scope_boundary(&n.qualified_name, name))
        .collect();
    let own: Vec<Node> = partial
        .iter()
        .filter(|n| same_language_family(n.language, r.language))
        .cloned()
        .collect();
    let pool = if own.is_empty() { partial } else { own };
    let chosen = prefer_call_site_file(pool, &r.file_path)
        .into_iter()
        .next()?;
    Some(resolved(r, &chosen, 0.85))
}
