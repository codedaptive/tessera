//! `rust_path_target`: the item a Rust path names, walking the modules as Rust does.

use std::collections::HashSet;

use super::rust_local_use_path::rust_local_use_path;
use super::rust_type_member::rust_type_member;
use crate::rust::modules::rust_crate_root_module;
use crate::rust::modules::rust_module_at;
use crate::rust::modules::rust_ref_offset;
use crate::rust::modules::rust_use_items_at;
use crate::rust::modules::rust_use_path_items;
use crate::rust::modules::rust_visible_use_at;
use crate::rust::uses::rust_uses_of;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// Kinds a path to a module's item names: a module-level `const` or `static` (extracted as a variable) too, never a
/// method; the module's own items only, so never an impl's `const` (name-matcher.ts:11145-11150).
fn is_path_item_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Function
            | NodeKind::Struct
            | NodeKind::Union
            | NodeKind::Enum
            | NodeKind::Trait
            | NodeKind::TypeAlias
            | NodeKind::Constant
            | NodeKind::Variable
    )
}

fn is_bare(head: &str) -> bool {
    !matches!(head, "crate" | "self" | "super")
}

/// The item a Rust path written in `r`'s file names (the fork's `rustPathTarget`, name-matcher.ts:11172-11258):
/// `crate::util::take`, `super::Item` (from an inline `mod tests { }` too), `util::take` through a module a `use` binds,
/// a project crate's by its name; walking the modules from the one the path is written in, else, as a 2015 path, from
/// its crate's root, to what the last module declares, passes on or globs in: a function, a type, a trait, a module's
/// `const` or `static`, and in a `use` (an `imports` reference) an enum's variant. A call through a type its path or a
/// `use` names (`crate::content::Store::put()`, `Storage::row_store()` under `use crate::storage::Storage;`; Rust names
/// its modules in snake_case, its types in CamelCase) is to that type's associated item or variant
/// (`rust_type_member`). A head a block's `use` binds is the path that `use` names (`rust_local_use_path`). `None` when
/// the path names no module the project holds, or one holding nothing by that name; through a type outside a call, or
/// through `Self`, or through a type no project `use` binds where it is written alone; for one whose head a `use` takes
/// from the standard library (`fs::read` under `use std::fs;`), whatever module of that name the project has; and for
/// a head a `mod` in a block around it declares.
pub(crate) fn rust_path_target(r: &UnresolvedRef, cx: RustCx) -> Option<Node> {
    let name = r.reference_name.strip_prefix("::").unwrap_or(&r.reference_name);
    let mut segs: Vec<String> = name.split("::").map(String::from).collect();
    let ident = |s: &String| {
        s.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
            && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
    };
    if segs.len() < 2 || !segs.iter().all(ident) {
        return None;
    }
    let variants = r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports);
    let offset = rust_ref_offset(r, cx);
    // name-matcher.ts:11182-11185: a path through a type is a call's alone, never `Self`'s, and a type written alone
    // must be one a project `use` binds there.
    let owner = &segs[segs.len() - 2];
    let typed = !variants && owner.starts_with(|c: char| c.is_ascii_uppercase());
    let lone_type = typed && segs.len() == 2;
    let owner_use = if lone_type { rust_visible_use_at(owner, &r.file_path, offset, cx) } else { None };
    if typed
        && (r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
            || owner == "Self"
            || (lone_type && owner_use.as_ref().is_none_or(|u| u.paths.is_empty())))
    {
        return None;
    }
    let from = rust_module_at(&r.file_path, offset, cx);
    if is_bare(&segs[0]) {
        // name-matcher.ts:11189-11222: a block-local `use` of the head, never for a type written alone.
        segs = rust_local_use_path(segs, &r.file_path, offset, from.block, !variants && !lone_type, cx)?;
    }
    let bare = is_bare(&segs[0]);
    // name-matcher.ts:11225-11227: a type a `use` binds is that `use`'s, wherever it is written.
    let scope = owner_use
        .and_then(|u| u.paths.first().map(|p| format!("{}\0{}", u.block.map_or(-1, |b| b as i64), p.at)))
        .unwrap_or_default();
    let block = from.block.map_or(-1, |b| b as i64);
    let key = format!("{}\0{block}\0{}\0{scope}\0{}", r.file_path, u8::from(variants), segs.join("::"));
    if let Some(hit) = cx.memo.path_targets.get(&key) {
        return hit.and_then(|id| cx.ctx.get_node_by_id(&id));
    }
    // name-matcher.ts:11231-11246: the items a path's segments name.
    let named = |path: &[String]| -> Option<Vec<Node>> {
        if let [alone] = path {
            let ids = rust_use_items_at(alone, r, cx)?;
            return Some(ids.iter().filter_map(|id| cx.ctx.get_node_by_id(id)).collect());
        }
        let items = rust_use_path_items(path, &from, cx, &mut HashSet::new());
        // A module declaring the head with a `#[path]` of its own: another module of that name at the root is not it.
        if items.is_some() || !bare || rust_uses_of(&from.file, cx).path_mods.contains(&path[0]) {
            return items;
        }
        let root = rust_crate_root_module(&r.file_path, cx)?;
        rust_use_path_items(path, &root, cx, &mut HashSet::new())
    };
    // name-matcher.ts:11247-11255: a typed path's type, then its member; else the path's own item.
    let target = if typed {
        let (member, ty) = segs.split_last()?;
        named(ty).unwrap_or_default().iter().find_map(|t| rust_type_member(t, member, cx))
    } else {
        named(&segs)
            .unwrap_or_default()
            .into_iter()
            .find(|n| is_path_item_kind(n.kind) || (variants && n.kind == NodeKind::EnumMember))
    };
    cx.memo.path_targets.put(key, target.as_ref().map(|t| t.id.clone()));
    target
}
