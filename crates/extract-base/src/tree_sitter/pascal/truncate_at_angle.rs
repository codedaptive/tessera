//! The fork's `replace(/<.*$/, '')` on a Pascal routine's lowercased short name (tree-sitter.ts:9315).

/// `text` cut at the first `<` that has no line terminator after it (the regex's `.` matches none, and `$` is the
/// end of the text): `add<t>` is `add`.
pub(crate) fn truncate_at_angle(text: &str) -> &str {
    let terminator = text
        .char_indices()
        .rfind(|(_, c)| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
        .map_or(0, |(at, c)| at + c.len_utf8());
    text[terminator..].find('<').map_or(text, |at| &text[..terminator + at])
}
