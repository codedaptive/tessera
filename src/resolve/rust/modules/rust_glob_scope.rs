//! `rust_glob_scope`: does one of a file's globs bring a candidate in?

use super::is_rust_module_item_kind::is_rust_module_item_kind;
use super::rust_glob_covers::rust_glob_covers;
use super::rust_glob_items::rust_glob_items;
use crate::resolve::rust::uses::RustUses;
use crate::resolve::rust::RustCx;
use crate::resolve::types::UnresolvedRef;
use crate::shared::Node;

/// Whether one of the globs of `r`'s file brings in `candidate` (the fork's `rustGlobScope`): by the modules they walk
/// to, when those can be followed and the candidate is a module item; else by the module names they end in
/// (`rust_glob_covers`).
pub(crate) fn rust_glob_scope(name: &str, candidate: &Node, uses: &RustUses, r: &UnresolvedRef, cx: RustCx) -> bool {
    let ids = if is_rust_module_item_kind(candidate.kind) { rust_glob_items(name, &r.file_path, cx) } else { None };
    match ids {
        Some(ids) => ids.contains(&candidate.id),
        None => rust_glob_covers(uses, candidate, r),
    }
}
