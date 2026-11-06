//! `match_rust_type_path_method`: a multi-segment module path names only the walked type's impl.

use super::{rust_impl_self_items, rust_walked_items};
use crate::rust::calls::rust_methods_named;
use crate::rust::modules::rust_crate_root_module;
use crate::rust::modules::rust_ref_offset;
use crate::rust::modules::rust_use_path_items;
use crate::rust::RustCx;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::NodeKind;

/// A non-absolute path of at least three segments containing only ASCII alphanumeric/underscore bytes:
/// the type starts uppercase, module segments do not, and the method's case is unrestricted.
fn type_path_segments(name: &str) -> Option<Vec<String>> {
    if name.starts_with("::") {
        return None;
    }
    let segs: Vec<String> = name.split("::").map(String::from).collect();
    if segs.len() < 3
        || !segs
            .iter()
            .all(|s| s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'))
    {
        return None;
    }
    let (modules, ty) = (&segs[..segs.len() - 2], &segs[segs.len() - 2]);
    if !ty.starts_with(char::is_uppercase)
        || modules.iter().any(|s| s.starts_with(char::is_uppercase))
    {
        return None;
    }
    Some(segs)
}

pub(crate) fn match_rust_type_path_method(r: &UnresolvedRef, cx: RustCx) -> Option<ResolvedRef> {
    let segs = type_path_segments(&r.reference_name)?;
    let method = segs.last()?;
    let ty = &segs[segs.len() - 2];
    let head = &segs[0];
    if matches!(head.as_str(), "std" | "core" | "alloc") {
        return None;
    }
    let offset = rust_ref_offset(r, cx);
    let bare = !matches!(head.as_str(), "crate" | "self" | "super");
    if bare && super::rust_type_path_blocked(head, r, cx) {
        return None;
    }
    let path = &segs[..segs.len() - 1];
    let types = path_types(path, bare, offset, r, cx);
    if types.is_empty() {
        return None;
    }
    let methods: Vec<_> = rust_methods_named(ty, method, cx)
        .into_iter()
        .filter(|m| {
            rust_impl_self_items(m, cx)
                .is_some_and(|items| items.iter().any(|n| types.iter().any(|t| t.id == n.id)))
        })
        .collect();
    if methods.len() != 1 {
        return None;
    }
    Some(ResolvedRef::new(
        r,
        &methods[0].id,
        if methods[0].file_path == r.file_path {
            0.9
        } else {
            0.8
        },
        ResolvedBy::QualifiedName,
    ))
}

fn path_types(
    path: &[String],
    bare: bool,
    offset: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Vec<::shared::Node> {
    let mut walked = rust_walked_items(path, &r.file_path, offset, cx);
    if walked.is_none() && bare {
        if let Some(root) = rust_crate_root_module(&r.file_path, cx) {
            walked = rust_use_path_items(path, &root, cx, &mut std::collections::HashSet::new());
        }
    }
    walked
        .unwrap_or_default()
        .into_iter()
        .filter(|n| {
            n.language == Language::Rust
                && matches!(n.kind, NodeKind::Struct | NodeKind::Enum | NodeKind::Union)
        })
        .collect()
}
