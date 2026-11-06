//! `rust_value_type`: only written construction, binding and return-type evidence types a value.

use super::{
    rust_call_value_type, rust_field_value, rust_local_type, rust_trailing_call, rust_unwrapped,
};
use crate::rust::scopes::split_rust_top_level;
use crate::rust::scopes::RustScopes;
use crate::rust::types::rust_captures;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;

pub(crate) fn rust_value_type(
    value: &str,
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    // Share a recursion budget across bindings, fields and call returns to stop cyclic initializer evidence.
    if depth > 3 {
        return None;
    }
    let (v, unwraps, awaits) = super::rust_value_effects(value);
    let v = v
        .trim_start_matches('&')
        .trim_start()
        .trim_start_matches("mut ")
        .trim_start();
    let local = |text: String| RustWrittenType {
        text,
        file: r.file_path.clone(),
        at,
        ..Default::default()
    };
    if let Some(text) = literal_type(v) {
        return Some(local(text.to_string()));
    }
    if let Some(inner) = v.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        if split_rust_top_level(inner, b',').len() == 1 && !inner.trim_end().ends_with(',') {
            return rust_unwrapped(
                rust_value_type(inner, at, scopes, r, cx, depth + 1)?,
                unwraps,
            );
        }
        return Some(local("()".into()));
    }
    if let Some(call) = rust_trailing_call(v) {
        return rust_call_value_type(call, (unwraps, awaits), at, scopes, r, cx, depth);
    }
    if let Some(m) = rust_captures(r"^([\s\S]+?)\s*\.\s*([A-Za-z_]\w*|\d+)$", v) {
        return rust_unwrapped(
            rust_field_value(&m[1], &m[2], at, scopes, r, cx, depth)?,
            unwraps,
        );
    }
    if let Some(m) = rust_captures(
        r"^((?:[A-Za-z_]\w*\s*::\s*)*[A-Z]\w*)\s*(?:::\s*<[^{}]*>\s*)?\{",
        v,
    ) {
        return rust_unwrapped(local(constructed_type(&m[1])), unwraps);
    }
    path_value(v, unwraps, at, scopes, r, cx, depth)
}

/// A bare or path value: a lowercase name is a local binding's type, any other path the type it constructs.
fn path_value(
    v: &str,
    unwraps: usize,
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    rust_captures(r"^[A-Za-z_]\w*(?:\s*::\s*[A-Za-z_]\w*)*$", v)?;
    if v.starts_with(char::is_lowercase) && !v.contains("::") {
        return rust_unwrapped(rust_local_type(v, at, scopes, r, cx, depth)?, unwraps);
    }
    rust_unwrapped(
        RustWrittenType {
            text: constructed_type(v),
            file: r.file_path.clone(),
            at,
            ..Default::default()
        },
        unwraps,
    )
}

fn constructed_type(path: &str) -> String {
    let mut parts: Vec<_> = path.split("::").map(str::trim).collect();
    if parts.len() > 1 && parts[parts.len() - 2].starts_with(char::is_uppercase) {
        parts.pop();
    }
    parts.join("::")
}

fn literal_type(v: &str) -> Option<&'static str> {
    if v.starts_with(['"', '\'', '[', '|'])
        || v.starts_with("move |")
        || v.starts_with("r#")
        || v.starts_with("b\"")
        || v.bytes().next().is_some_and(|c| c.is_ascii_digit())
        || matches!(v, "true" | "false")
    {
        return Some("()");
    }
    if v.starts_with("vec!") {
        return Some("Vec<_>");
    }
    if v.starts_with("format!") {
        return Some("String");
    }
    None
}
