//! `skip_whitespace`: the position after a run of whitespace.

/// The byte offset of the first non-whitespace character at or after `i`.
pub(super) fn skip_whitespace(s: &str, i: usize) -> usize {
    let rest = &s[i..];
    i + (rest.len() - rest.trim_start().len())
}
