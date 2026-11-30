//! `vb_type_owners`: the parts of the one project type a VB.NET name means.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Language, Node, NodeKind};

use super::is_vb_module;

/// The kinds a type a value is read through can be: the fork's `VB_READ_TYPE_KINDS` (vbnet-receivers.ts:1411).
const READ_TYPE_KINDS: [NodeKind; 4] = [
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Interface,
    NodeKind::Enum,
];

/// The parts of the one project type named `head`, case aside, those in the reference's file first (fork
/// `typesNamedAt`, vbnet-receivers.ts:812-855, reduced to a name written with no qualifier; its candidates come from
/// `projectTypesNamed` :437-439, `getNodesByLowerName`). `None` when no VB.NET class, structure, interface or enum
/// has the name; when one of them is nested in a class, structure or interface that is not a
/// `Module` (fork `enclosingType` :745: a nested type is in scope by name only where its container is, which this does
/// not look up); and when they are not all one type, one lowercased qualified name in one directory (the fork's
/// `projectOf` :630 is not ported, so different projects' namesakes count as different types).
pub(crate) fn vb_type_owners(
    head: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Vec<Node>> {
    let candidates: Vec<Node> = ctx
        .shared_nodes_by_lower_name(head)
        .iter()
        .cloned()
        .filter(|n| n.language == Language::Vbnet && READ_TYPE_KINDS.contains(&n.kind))
        .collect();
    let first = candidates.first()?;
    let qualified = first.qualified_name.to_lowercase();
    let directory = directory_of(&first.file_path);
    let one_type = candidates.iter().all(|n| {
        n.qualified_name.to_lowercase() == qualified && directory_of(&n.file_path) == directory
    });
    if !one_type || is_nested(&first.qualified_name, ctx) {
        return None;
    }
    let (mut owners, others): (Vec<Node>, Vec<Node>) = candidates
        .into_iter()
        .partition(|n| n.file_path == r.file_path);
    owners.extend(others);
    Some(owners)
}

fn directory_of(file_path: &str) -> &str {
    file_path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// Whether the type of qualified name `qualified` sits inside a VB.NET class, structure or interface that is not a
/// `Module`.
fn is_nested(qualified: &str, ctx: &dyn ResolutionContext) -> bool {
    let Some((parent, _)) = qualified.rsplit_once("::") else {
        return false;
    };
    ctx.get_nodes_by_qualified_name(parent).iter().any(|n| {
        n.language == Language::Vbnet
            && matches!(
                n.kind,
                NodeKind::Class | NodeKind::Struct | NodeKind::Interface
            )
    }) && !is_vb_module(parent, ctx)
}
