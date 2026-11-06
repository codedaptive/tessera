//! `rust_path_return`: read call signatures, with written-owner fallbacks for outside types and new/default.

use super::{rust_signature_type, rust_unwrapped};
use crate::rust::calls::rust_owned_methods;
use crate::rust::paths::rust_use_path;
use crate::rust::paths::rust_walked_items;
use crate::rust::types::rust_path_head;
use crate::rust::types::rust_read_type;
use crate::rust::types::rust_type_lookup;
use crate::rust::types::RustTypeKind;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

pub(crate) fn rust_path_return(
    callee: &str,
    at: usize,
    unwraps: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<RustWrittenType> {
    let (path, method, _) = rust_path_head(callee)?;
    let owner = path
        .last()
        .is_some_and(|p| p.starts_with(char::is_uppercase));
    let written = RustWrittenType {
        text: path.join("::"),
        file: r.file_path.clone(),
        at,
        ..Default::default()
    };
    let functions = if owner {
        let read = rust_read_type(&written, r, cx);
        let RustTypeKind::Named { name, path, .. } = read.kind else {
            return None;
        };
        let lookup = rust_type_lookup(&name, &path, &read.written.file, read.written.at, r, cx);
        if lookup.1 {
            return Some(written);
        }
        let methods = rust_owned_methods(&lookup.3, &method, &lookup.0, r, cx);
        if methods.is_empty() {
            return (matches!(method.as_str(), "new" | "default") && unwraps == 0)
                .then_some(written);
        }
        methods
    } else {
        free_functions(&path, &method, at, r, cx)?
    };
    let value = rust_unwrapped(shared_signature(&functions, cx)?, unwraps)?;
    if owner
        && (value.text.trim() == "Self"
            || rust_path_head(&value.text).is_some_and(|(_, n, _)| path.last() == Some(&n)))
    {
        return Some(written);
    }
    Some(value)
}

/// The return type every candidate's signature writes; `None` when there is none or they differ.
fn shared_signature(functions: &[Node], cx: RustCx) -> Option<RustWrittenType> {
    let made = rust_signature_type(functions.first()?, cx)?;
    functions
        .iter()
        .all(|f| rust_signature_type(f, cx).is_some_and(|v| v.text == made.text))
        .then_some(made)
}

fn free_functions(
    path: &[String],
    method: &str,
    at: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<Vec<::shared::Node>> {
    let all: Vec<_> = cx
        .ctx
        .get_nodes_by_name(method)
        .into_iter()
        .filter(|n| n.language == Language::Rust && n.kind == NodeKind::Function)
        .collect();
    let same: Vec<_> = all
        .iter()
        .filter(|n| n.file_path == r.file_path)
        .cloned()
        .collect();
    if path.is_empty() && !same.is_empty() {
        return Some(same);
    }
    let mut full = if let Some(first) = path.first() {
        rust_use_path(first, &r.file_path, Some(at), cx).unwrap_or_else(|| vec![first.clone()])
    } else {
        rust_use_path(method, &r.file_path, Some(at), cx)?
    };
    if !path.is_empty() {
        full.extend_from_slice(&path[1..]);
        full.push(method.to_string());
    }
    let walked = rust_walked_items(&full, &r.file_path, at, cx)?;
    Some(
        all.into_iter()
            .filter(|n| walked.iter().any(|w| w.id == n.id))
            .collect(),
    )
}
