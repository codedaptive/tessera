//! `is_js_space`: whether a character is one JavaScript's `\s` and `trim` count as white space.

/// Whether `c` is in JavaScript's white-space set, which the fork's regexes (`\s`) and `String.prototype.trim` read
/// text with: Rust's Unicode white space less U+0085 (NEL, a control character to JavaScript), plus U+FEFF (the byte
/// order mark, white space to JavaScript).
pub(super) fn is_js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}
