//! The fork's name heuristic with same-directory ranking disabled and Rust scope acceptance.

use crate::resolve::{
    name_match::{is_lexically_reachable, is_visible_across_files},
    rust::{scope::is_rust_name_in_scope, RustCx},
    types::{is_inheritance_ref, UnresolvedRef},
};
use crate::shared::{Node, NodeKind};

fn nested_type(node: &Node, cx: RustCx) -> bool {
    let Some((owner, _)) = node.qualified_name.rsplit_once("::") else {
        return false;
    };
    cx.ctx.get_nodes_in_file(&node.file_path).iter().any(|parent| {
        parent.qualified_name == owner
            && matches!(
                parent.kind,
                NodeKind::Class | NodeKind::Struct | NodeKind::Interface | NodeKind::Enum
                    | NodeKind::Trait | NodeKind::Protocol
            )
    })
}

/// The shared picker always ranks sibling files and cannot apply a language acceptance predicate.
/// Rust siblings are separate modules: filter before ranking, then prefer same file, conventional folder, index order.
pub(super) fn pick_rust_name(
    r: &UnresolvedRef,
    kinds: &[NodeKind],
    dirs: &[&str],
    cx: RustCx,
) -> Option<String> {
    let candidates: Vec<Node> = cx.ctx.get_nodes_by_name(&r.reference_name).into_iter().filter(|node| {
        kinds.contains(&node.kind)
            && !(is_inheritance_ref(r) && node.id == r.from_node_id)
            && is_lexically_reachable(node, r, cx.ctx)
            && (node.file_path == r.file_path
                || (!nested_type(node, cx) && is_visible_across_files(node, r, cx.ctx)))
            && is_rust_name_in_scope(node, r, cx)
    }).collect();
    candidates.iter().find(|node| node.file_path == r.file_path)
        .or_else(|| candidates.iter().find(|node| dirs.iter().any(|dir| node.file_path.contains(dir))))
        .or_else(|| candidates.first())
        .map(|node| node.id.clone())
}
