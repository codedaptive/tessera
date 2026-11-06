//! `parse_from_clause`: the `from '...'` that ends an import or re-export.

use super::skip_whitespace::skip_whitespace;

/// `from`, optional whitespace and a quoted source with no quote inside, at `i`: the source and the position after the
/// closing quote.
pub(super) fn parse_from_clause(s: &str, i: usize) -> Option<(String, usize)> {
    let rest = s[i..].strip_prefix("from")?;
    let quote_at = skip_whitespace(s, s.len() - rest.len());
    s[quote_at..]
        .chars()
        .next()
        .filter(|c| matches!(c, '\'' | '"'))?;
    let start = quote_at + 1;
    let len = s[start..].find(['\'', '"'])?;
    (len > 0).then(|| (s[start..start + len].to_string(), start + len + 1))
}
