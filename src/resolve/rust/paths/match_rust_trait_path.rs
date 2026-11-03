//! `match_rust_trait_path`: an outside trait's imported alias selects a project impl through its first argument.

use super::rust_use_path;
use crate::resolve::rust::{
    calls::{rust_first_arg_is, rust_pick_method},
    cargo::{rust_dependency_crates, rust_project_crates},
    modules::rust_ref_offset,
    scope::rust_trait_impl_header,
    types::RustCallResult,
    RustCx,
};
use crate::resolve::types::UnresolvedRef;
use crate::shared::{Language, NodeKind};

pub(crate) fn match_rust_trait_path(
    owner: &str,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> RustCallResult {
    let Some(path) = rust_use_path(owner, &r.file_path, Some(rust_ref_offset(r, cx)), cx) else {
        return RustCallResult::NotApplicable;
    };
    let Some(root) = path.first() else {
        return RustCallResult::NotApplicable;
    };
    if !matches!(root.as_str(), "std" | "core" | "alloc")
        && (rust_project_crates(cx).contains(root) || !rust_dependency_crates(cx).contains(root))
    {
        return RustCallResult::NotApplicable;
    }
    let Some(trait_name) = path.last() else {
        return RustCallResult::NotApplicable;
    };
    let mut methods: Vec<_> = cx
        .ctx
        .get_nodes_by_name(method)
        .into_iter()
        .filter(|m| m.language == Language::Rust && m.kind == NodeKind::Method)
        .filter(|m| rust_trait_impl_header(m, cx).is_some_and(|h| h.trait_name == *trait_name))
        .collect();
    if methods.is_empty() {
        return RustCallResult::NotApplicable;
    }
    methods.retain(|m| {
        rust_trait_impl_header(m, cx).is_some_and(|h| rust_first_arg_is(&h.self_ty, r, cx))
    });
    let owners: std::collections::HashSet<_> = methods
        .iter()
        .filter_map(|m| rust_trait_impl_header(m, cx).map(|h| h.self_ty))
        .collect();
    RustCallResult::Answer(if owners.len() == 1 {
        rust_pick_method(&methods, &[], r, 0.9, cx)
    } else {
        None
    })
}
