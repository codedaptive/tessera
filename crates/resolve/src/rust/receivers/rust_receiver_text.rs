//! `rust_receiver_text`: receiver evidence is read at the original UTF-16 reference's byte boundary.

use super::rust_field_chain_at::rust_field_chain_at;
use crate::rust::modules::rust_ref_offset;
use crate::rust::scope::rust_scoped_key;
use crate::rust::scope::rust_scopes_of;
use crate::rust::scopes::angle_close;
use crate::rust::scopes::ident_at;
use crate::rust::scopes::skip_space;
use crate::rust::scopes::RustScopes;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;

pub(super) fn args_end(s: &RustScopes, from: usize) -> Option<usize> {
    let mut p = skip_space(s.code.as_bytes(), from);
    if s.code.get(p..)?.starts_with("::") {
        p = skip_space(s.code.as_bytes(), p + 2);
        if s.code.as_bytes().get(p) != Some(&b'<') {
            return None;
        }
        p = skip_space(
            s.code.as_bytes(),
            angle_close(s.code.as_bytes(), p, s.code.len())? + 1,
        );
    }
    (s.code.as_bytes().get(p) == Some(&b'('))
        .then(|| s.close.get(&p).copied().map(|end| end + 1))
        .flatten()
}

fn field_root(s: &RustScopes, from: usize) -> Option<(usize, bool)> {
    let b = s.code.as_bytes();
    if b.get(from) == Some(&b'(') { // a whole field chain only (name-matcher.ts:29719-29731)
        return rust_field_chain_at(s, from, s.close.get(&from)? + 1).map(|(e, _, t)| (e, t));
    }
    let mut p = from;
    let mut last = ident_at(&s.code, p)?;
    p += last.len();
    loop {
        let q = skip_space(b, p);
        if !s.code.get(q..)?.starts_with("::") {
            break;
        }
        let at = skip_space(b, q + 2);
        if b.get(at) == Some(&b'<') {
            p = angle_close(b, at, b.len())? + 1;
            break;
        }
        last = ident_at(&s.code, at)?;
        p = at + last.len();
    }
    let q = skip_space(b, p);
    if last.starts_with(char::is_uppercase) && b.get(q) == Some(&b'{') {
        return Some((s.close.get(&q)? + 1, true));
    }
    (p == from + last.len() && last.starts_with(|c: char| c.is_ascii_lowercase() || c == '_'))
        .then_some((p, false))
}

pub(crate) fn rust_receiver_text(r: &UnresolvedRef, cx: RustCx) -> Option<String> {
    let s = rust_scopes_of(&r.file_path, cx)?;
    let start = rust_ref_offset(r, cx);
    let b = s.code.as_bytes();
    if b.get(start.wrapping_sub(1))
        .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
    {
        return None;
    }
    if let Some(chain) = cx.memo.chains.get(&rust_scoped_key(r)) {
        return chained_receiver(&s, start, &chain, &r.reference_name);
    }
    walked_receiver(&s, start, &r.reference_name)
}

/// Scan fields after the root to the first call, returning the receiver before `method`'s dot. A bare root needs a
/// field hop before the call; a different method or an immediately repeated call of the same method is rejected.
fn walked_receiver(s: &RustScopes, start: usize, method: &str) -> Option<String> {
    let (mut p, typed) = field_root(s, start)?;
    let b = s.code.as_bytes();
    let mut hops = 0;
    loop {
        let dot = skip_space(b, p);
        if b.get(dot) != Some(&b'.') {
            return None;
        }
        let at = skip_space(b, dot + 1);
        let name_end = (at..b.len())
            .find(|i| !b[*i].is_ascii_alphanumeric() && b[*i] != b'_')
            .unwrap_or(b.len());
        let name = s.code.get(at..name_end)?;
        if let Some(end) = args_end(s, name_end) {
            if name != method || (hops == 0 && !typed) {
                return None;
            }
            let after = s.code.get(end..).unwrap_or_default();
            if crate::rust::types::rust_captures(
                &format!(r"^\s*\.\s*{}\s*\(", regex::escape(name)),
                after,
            )
            .is_some()
            {
                return None;
            }
            return Some(s.code.get(start..dot)?.trim().to_string());
        }
        if matches!(name, "" | "await") {
            return None;
        }
        p = name_end;
        hops += 1;
    }
}

fn chained_receiver(
    s: &RustScopes,
    start: usize,
    chain: &[String],
    method: &str,
) -> Option<String> {
    let root = chain.first()?;
    if ident_at(&s.code, start)? != root {
        return None;
    }
    let b = s.code.as_bytes();
    let mut p = start + root.len();
    let mut end = p;
    for link in chain
        .iter()
        .skip(1)
        .cloned()
        .chain(std::iter::once(format!("{method}()")))
    {
        end = p;
        let dot = skip_space(b, p);
        if b.get(dot) != Some(&b'.') {
            return None;
        }
        let at = skip_space(b, dot + 1);
        let name = link.trim_end_matches("()");
        if !s.code.get(at..)?.starts_with(name) {
            return None;
        }
        let args = args_end(s, at + name.len());
        if link.ends_with("()") != args.is_some() {
            return None;
        }
        p = args.unwrap_or(at + name.len());
    }
    Some(s.code.get(start..end)?.trim().to_string())
}
