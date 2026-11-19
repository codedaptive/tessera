//! `is_js_word_char`: the fork's `[\w$]`.

/// The fork's `[\w$]`: JavaScript's `\w` is ASCII-only.
pub(super) fn is_js_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}
