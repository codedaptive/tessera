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

/// A bare or `::` path value (fork 4fdda779 name-matcher.ts:12533-12542). One segment starting `[a-z_]` is a
/// local binding's type. A last segment that is not uppercase-initial, or is a SCREAMING_CASE constant longer
/// than one character, has no type. Bare `None` is `Option<_>`; a unit variant `A::B` is its enum `A`; both are
/// taken as written, without `?`/`.unwrap()` peeling, as the fork does. Any other path is the type it names.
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
    let segments: Vec<_> = v.split("::").map(str::trim).collect();
    let last = *segments.last()?;
    if segments.len() == 1 && last.starts_with(|c: char| c.is_ascii_lowercase() || c == '_') {
        return rust_unwrapped(rust_local_type(last, at, scopes, r, cx, depth)?, unwraps);
    }
    let screaming = last.len() > 1 && rust_captures(r"^[A-Z][A-Z0-9_]*$", last).is_some();
    if !last.starts_with(|c: char| c.is_ascii_uppercase()) || screaming {
        return None;
    }
    let local = |text: String| RustWrittenType {
        text,
        file: r.file_path.clone(),
        at,
        ..Default::default()
    };
    if segments.len() == 1 && last == "None" {
        return Some(local("Option<_>".into()));
    }
    let parent = segments.len().checked_sub(2).map(|i| segments[i]);
    if parent.is_some_and(|p| p.starts_with(|c: char| c.is_ascii_uppercase())) {
        return Some(local(segments[..segments.len() - 1].join("::")));
    }
    rust_unwrapped(local(segments.join("::")), unwraps)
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
