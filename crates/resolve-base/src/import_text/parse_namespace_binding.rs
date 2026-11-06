//! `parse_namespace_binding`: the `* as ns` of a namespace import.

use super::ident_end::ident_end;
use super::skip_whitespace::skip_whitespace;

/// `*`, `as`, whitespace and an identifier, then optional whitespace, at `i`: the identifier and the position after.
pub(super) fn parse_namespace_binding(s: &str, i: usize) -> Option<(String, usize)> {
    let after_star = s[i..].strip_prefix('*')?;
    let as_at = skip_whitespace(s, s.len() - after_star.len());
    let after_as = s[as_at..].strip_prefix("as")?;
    let name_start = s.len() - after_as.len();
    let name_at = skip_whitespace(s, name_start);
    if name_at == name_start {
        return None;
    }
    let end = ident_end(s, name_at)?;
    Some((s[name_at..end].to_string(), skip_whitespace(s, end)))
}
