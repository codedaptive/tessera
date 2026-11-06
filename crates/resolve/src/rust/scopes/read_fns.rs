//! `read_fns`: the functions with bodies in blanked Rust text.

use std::collections::HashMap;

use super::angle_close::angle_close;
use super::ident_at::ident_at;
use super::rust_fn::RustFn;
use super::skip_space::skip_space;
use super::word_at::word_at;
use super::word_hits::word_hits;

/// From a parameter list's `)`: the body's `{` (the first past the return type and `where` clause; a `;` or `}` first
/// is a declaration, which binds nothing) and where the `where` clause's text starts.
fn body_after(b: &[u8], params_end: usize, close: &HashMap<usize, usize>) -> (Option<usize>, Option<usize>) {
    let n = b.len();
    let mut where_at = None;
    let mut q = params_end + 1;
    while q < n {
        let c = b[q];
        if c == b'{' {
            return (Some(q), where_at);
        }
        if c == b';' || c == b'}' {
            break;
        }
        if c == b'(' || c == b'[' {
            q = close.get(&q).copied().unwrap_or(n) + 1;
            continue;
        }
        if where_at.is_none() && c == b'w' && word_at(b, q, "where") {
            where_at = Some(q + 5);
        }
        q += 1;
    }
    (None, where_at)
}

/// Every `fn name<…>(…) … { … }` of `code` (comments and literals blanked), in source order (the fork's function pass
/// of `readRustScopes`).
pub(super) fn read_fns(code: &str, close: &HashMap<usize, usize>) -> Vec<RustFn> {
    let b = code.as_bytes();
    let n = b.len();
    let mut fns = Vec::new();
    for at in word_hits(b, "fn") {
        let mut p = skip_space(b, at + 2);
        let Some(name) = ident_at(code, p) else {
            continue;
        };
        p = skip_space(b, p + name.len());
        let mut generics = String::new();
        if b.get(p) == Some(&b'<') {
            let Some(end) = angle_close(b, p, n) else {
                continue;
            };
            generics = code.get(p + 1..end).unwrap_or_default().to_string();
            p = skip_space(b, end + 1);
        }
        if b.get(p) != Some(&b'(') {
            continue;
        }
        let Some(&params_end) = close.get(&p) else {
            continue;
        };
        let (Some(body), where_at) = body_after(b, params_end, close) else {
            continue;
        };
        let where_clause = where_at.and_then(|w| code.get(w..body)).unwrap_or_default();
        fns.push(RustFn {
            at,
            generics,
            where_clause: where_clause.to_string(),
            from: p,
            to: close.get(&body).copied().unwrap_or(n),
            params_end,
            body,
        });
    }
    fns
}
