//! JavaScript's `String.prototype.trim` on a `&str`.

use super::is_js_space_char;

/// `text` without the leading and trailing characters JavaScript's `trim` removes.
pub(crate) fn js_trimmed(text: &str) -> &str {
    text.trim_matches(is_js_space_char)
}
