//! `rust_call_value_type`: value types from method signatures, receiver-preserving clone and written constructors.

use super::{rust_method_return, rust_path_return, rust_unwrapped, rust_value_type};
use crate::rust::scopes::RustScopes;
use crate::rust::types::rust_captures;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;

pub(crate) fn rust_call_value_type(
    call: (&str, &str),
    effects: (usize, usize),
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    let (callee, args) = call;
    let (unwraps, awaits) = effects;
    if let Some(m) = rust_captures(
        r"^([\s\S]+?)\s*\.\s*([a-z_]\w*)\s*(?:::\s*<([^()]*)>)?$",
        callee,
    ) {
        if m[2] == "clone" && args.trim().is_empty() {
            return rust_unwrapped(
                rust_value_type(&m[1], at, scopes, r, cx, depth + 1)?,
                unwraps,
            );
        }
        return rust_method_return(
            &m[1],
            &m[2],
            (!m[3].is_empty()).then_some(m[3].as_str()),
            unwraps,
            awaits,
            at,
            scopes,
            r,
            cx,
            depth,
        );
    }
    let normalized = regex::Regex::new(r"::<[^()]*>$")
        .ok()?
        .replace(callee, "")
        .split_whitespace()
        .collect::<String>();
    if let Some(m) = rust_captures(
        r"^(?:(?:std|alloc)::(?:boxed|rc|sync)::)?(Box|Rc|Arc)::(?:new|pin|from)$",
        &normalized,
    ) {
        let mut held = rust_value_type(args, at, scopes, r, cx, depth + 1)?;
        if unwraps > 0 {
            return None;
        }
        held.wrappers.insert(0, m[1].clone());
        return Some(held);
    }
    if normalized
        .rsplit("::")
        .next()?
        .starts_with(char::is_uppercase)
    {
        let mut parts: Vec<_> = normalized.split("::").collect();
        if parts.len() > 1 && parts[parts.len() - 2].starts_with(char::is_uppercase) {
            parts.pop();
        }
        return rust_unwrapped(
            RustWrittenType {
                text: parts.join("::"),
                file: r.file_path.clone(),
                at,
                ..Default::default()
            },
            unwraps,
        );
    }
    rust_path_return(&normalized, at, unwraps, r, cx)
}
