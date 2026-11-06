//! `match_rust_trait_path`: an outside trait's imported alias selects a project impl through its first argument.

use super::rust_use_path;
use crate::rust::calls::rust_first_arg_is;
use crate::rust::calls::rust_pick_method;
use crate::rust::cargo::rust_dependency_crates;
use crate::rust::cargo::rust_project_crates;
use crate::rust::modules::rust_ref_offset;
use crate::rust::scope::rust_trait_impl_header;
use crate::rust::types::RustCallResult;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::NodeKind;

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
