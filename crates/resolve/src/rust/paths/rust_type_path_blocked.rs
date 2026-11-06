//! `rust_type_path_blocked`: block-local use/module heads and outside roots block module-path matching.

use crate::resolve::rust::{
    cargo::{rust_dependency_crates, rust_project_crates},
    modules::{rust_ref_offset, rust_visible_use_at},
    scope::rust_scopes_of,
    scopes::rust_inner_block_at,
    uses::{rust_block_at, rust_uses_of},
    RustCx,
};
use crate::resolve::types::UnresolvedRef;

pub(crate) fn rust_type_path_blocked(head: &str, r: &UnresolvedRef, cx: RustCx) -> bool {
    let offset = rust_ref_offset(r, cx);
    let bound = rust_visible_use_at(head, &r.file_path, offset, cx);
    if bound.as_ref().is_some_and(|u| {
        (!u.std.is_empty() && u.paths.is_empty()) || (u.block.is_some() && !u.paths.is_empty())
    }) {
        return true;
    }
    let uses = rust_uses_of(&r.file_path, cx);
    let module = rust_block_at(&uses.blocks, offset);
    if let Some(scopes) = rust_scopes_of(&r.file_path, cx) {
        if uses
            .blocks
            .iter()
            .filter(|b| b.name == head && b.parent == module)
            .any(|b| {
                rust_inner_block_at(&scopes, b.open).is_some_and(|inner| {
                    Some(inner.0) != module.map(|i| uses.blocks[i].open)
                        && inner.0 < offset
                        && offset < inner.1
                })
            })
        {
            return true;
        }
    }
    !rust_project_crates(cx).contains(head) && rust_dependency_crates(cx).contains(head)
}
