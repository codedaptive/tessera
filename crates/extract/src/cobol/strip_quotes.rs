//! cobol.ts's `.replace(/^['"]|['"]$/g, '')`: one quote off each end.

/// `text` without one leading and one trailing `'` or `"`; a lone quote leaves the empty string.
pub(crate) fn strip_quotes(text: &str) -> &str {
    let is_quote = |c: char| c == '\'' || c == '"';
    let text = text.strip_prefix(is_quote).unwrap_or(text);
    text.strip_suffix(is_quote).unwrap_or(text)
}
