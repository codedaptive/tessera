//! `rust_path_target`: the item a Rust path names, walking the modules as Rust does.

use std::collections::HashSet;

use crate::rust::modules::rust_crate_root_module;
use crate::rust::modules::rust_module_at;
use crate::rust::modules::rust_ref_offset;
use crate::rust::modules::rust_use_path_items;
use crate::rust::modules::rust_visible_use_at;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// Kinds a path to a module's item names: never a method, nor a variable (an impl's `const`, a `static`).
fn is_path_item_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Function | NodeKind::Struct | NodeKind::Union | NodeKind::Enum | NodeKind::Trait | NodeKind::TypeAlias | NodeKind::Constant
    )
}

/// The item a Rust path written in `r`'s file names (the fork's `rustPathTarget`): `crate::util::take`, `super::Item`
/// (from an inline `mod tests { }` too), `util::take` through a module a `use` binds, a project crate's by its name;
/// walking the modules from the one the path is written in, else, as a 2015 path, from its crate's root, to what the
/// last module declares, passes on or globs in: a function, a type, a trait, a constant, and in a `use` (an `imports`
/// reference) an enum's variant. Never a method, an associated item or a function's local item. `None` when the path
/// names no module the project holds, or one holding nothing by that name; through a type by its name (`Foo::new`,
/// `io::Error::new`: Rust names its modules in snake_case) outside a `use`; and for one whose head a `use` takes from
/// the standard library (`fs::read` under `use std::fs;`), whatever module of that name the project has.
pub(crate) fn rust_path_target(r: &UnresolvedRef, cx: RustCx) -> Option<Node> {
    let name = r.reference_name.strip_prefix("::").unwrap_or(&r.reference_name);
    let segs: Vec<String> = name.split("::").map(String::from).collect();
    let ident = |s: &String| {
        s.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
            && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
    };
    if segs.len() < 2 || !segs.iter().all(ident) {
        return None;
    }
    let variants = r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports);
    if !variants && segs[segs.len() - 2].starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    let offset = rust_ref_offset(r, cx);
    let from = rust_module_at(&r.file_path, offset, cx);
    let bare = !matches!(segs[0].as_str(), "crate" | "self" | "super");
    if bare && rust_visible_use_at(&segs[0], &r.file_path, offset, cx).is_some_and(|u| !u.std.is_empty() && u.paths.is_empty()) {
        return None;
    }
    let block = from.block.map_or(-1, |b| b as i64);
    let key = format!("{}\0{block}\0{}\0{}", r.file_path, u8::from(variants), segs.join("::"));
    if let Some(hit) = cx.memo.path_targets.get(&key) {
        return hit.and_then(|id| cx.ctx.get_node_by_id(&id));
    }
    let mut items = rust_use_path_items(&segs, &from, cx, &mut HashSet::new());
    if items.is_none() && bare {
        if let Some(root) = rust_crate_root_module(&r.file_path, cx) {
            items = rust_use_path_items(&segs, &root, cx, &mut HashSet::new());
        }
    }
    let target = items
        .unwrap_or_default()
        .into_iter()
        .find(|n| is_path_item_kind(n.kind) || (variants && n.kind == NodeKind::EnumMember));
    cx.memo.path_targets.put(key, target.as_ref().map(|t| t.id.clone()));
    target
}
