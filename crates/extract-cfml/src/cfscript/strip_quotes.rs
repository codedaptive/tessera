//! The fork's `text.replace(/^["']|["']$/g, '')`: one quote off each end of a written string.

/// `text` without one leading `"` or `'` and one trailing `"` or `'`; the two need not match. A lone quote is
/// removed once.
pub(crate) fn strip_quotes(text: &str) -> &str {
    let text = text.strip_prefix(['"', '\'']).unwrap_or(text);
    text.strip_suffix(['"', '\'']).unwrap_or(text)
}
