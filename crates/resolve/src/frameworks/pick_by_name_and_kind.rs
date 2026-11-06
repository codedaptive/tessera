//! Scope-aware selection for framework naming conventions.

use ::resolve_base::context::ResolutionContext;
use crate::name_match::is_lexically_reachable;
use crate::name_match::is_visible_across_files;
use ::resolve_base::types::is_inheritance_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use ::shared::NodeKind;

fn nested_type(node: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some((owner, _)) = node.qualified_name.rsplit_once("::") else {
        return false;
    };
    ctx.get_nodes_in_file(&node.file_path).iter().any(|parent| {
        parent.qualified_name == owner
            && matches!(
                parent.kind,
                NodeKind::Class
                    | NodeKind::Struct
                    | NodeKind::Interface
                    | NodeKind::Enum
                    | NodeKind::Trait
                    | NodeKind::Protocol
            )
    })
}

fn eligible(node: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    if is_inheritance_ref(r) && node.id == r.from_node_id {
        return false;
    }
    if !is_lexically_reachable(node, r, ctx) {
        return false;
    }
    node.file_path == r.file_path
        || (!nested_type(node, ctx) && is_visible_across_files(node, r, ctx))
}

/// Same file, same directory, preferred folder, then the first eligible indexed declaration.
/// Preferred folders share one rank; index order, not the folder list's order, breaks ties.
pub(super) fn pick_by_name_and_kind(
    r: &UnresolvedRef,
    kinds: &[NodeKind],
    preferred_dirs: &[&str],
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let candidates: Vec<Node> = ctx
        .get_nodes_by_name(&r.reference_name)
        .into_iter()
        .filter(|node| kinds.contains(&node.kind) && eligible(node, r, ctx))
        .collect();
    let directory = r.file_path.rsplit_once('/').map_or("", |(dir, _)| dir);
    candidates
        .iter()
        .find(|node| node.file_path == r.file_path)
        .or_else(|| {
            candidates.iter().find(|node| {
                node.file_path.rsplit_once('/').map_or("", |(dir, _)| dir) == directory
            })
        })
        .or_else(|| {
            candidates.iter().find(|node| {
                preferred_dirs
                    .iter()
                    .any(|dir| node.file_path.contains(dir))
            })
        })
        .or_else(|| candidates.first())
        .map(|node| node.id.clone())
}
