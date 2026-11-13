//! `is_js_space`: JavaScript's whitespace, as `String.prototype.trim` and `\s` read it.

/// True for a character JavaScript's `trim` removes and its `\s` matches: Unicode white space and line
/// terminators, plus U+FEFF, minus U+0085, which JavaScript does not count. The fork trims and splits with
/// those, so the port matches the same characters.
pub(crate) fn is_js_space(c: char) -> bool {
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
}
