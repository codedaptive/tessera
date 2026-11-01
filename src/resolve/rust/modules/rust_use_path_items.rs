//! `rust_use_path_items`: the items a `use` path names.

use std::collections::HashSet;

use super::rust_enum_variants::rust_enum_variants;
use super::rust_module::RustModule;
use super::rust_module_items::rust_module_items;
use super::rust_walk_modules::rust_walk_modules;
use super::walked::Walked;
use crate::resolve::rust::RustCx;
use crate::shared::{Node, NodeKind};

/// The items a `use` path names from `from` (the fork's `rustUsePathItems`): its last segment's, in the module the
/// rest walks to; or, when that segment's parent is an enum the module holds, the enum's variant (`use
/// crate::models::Mode::Fast` names `Fast` of that `Mode`, never a namesake's). Empty for a path from outside the
/// project; `None` for one the walk cannot follow, or a one-segment path.
pub(crate) fn rust_use_path_items(segs: &[String], from: &RustModule, cx: RustCx, seen: &mut HashSet<String>) -> Option<Vec<Node>> {
    let (last, head) = segs.split_last()?;
    if head.is_empty() {
        return None;
    }
    match rust_walk_modules(head, from, cx, 0) {
        Some(Walked::Outside) => return Some(Vec::new()),
        Some(Walked::Module(m)) => return rust_module_items(&m, last, cx, seen, false),
        None => {}
    }
    let (enum_name, owner_path) = head.split_last()?;
    let owner = if owner_path.is_empty() {
        Walked::Module(from.clone())
    } else {
        rust_walk_modules(owner_path, from, cx, 0)?
    };
    let Walked::Module(owner) = owner else {
        return Some(Vec::new());
    };
    let enums: Vec<Node> = rust_module_items(&owner, enum_name, cx, seen, false)
        .unwrap_or_default()
        .into_iter()
        .filter(|n| n.kind == NodeKind::Enum)
        .collect();
    if enums.is_empty() {
        return None;
    }
    Some(enums.iter().flat_map(|e| rust_enum_variants(e, last, cx)).collect())
}
