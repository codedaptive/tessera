//! `parse_braced_list`: a `{ ... }` specifier list.

/// `{`, a list of at least one character holding no brace, `}` at `i`: the list text and the position after the
/// closing brace. A list never holds a brace, so an unclosed list ends at the next brace instead of rescanning to the
/// end of the file, which keeps a file of unclosed lists linear. No length cap: a barrel's thousand-name list parses.
pub(super) fn parse_braced_list(s: &str, i: usize) -> Option<(&str, usize)> {
    let body = s[i..].strip_prefix('{')?;
    let len = body.find(['{', '}'])?;
    (len > 0 && body[len..].starts_with('}')).then(|| (&body[..len], i + 1 + len + 1))
}
