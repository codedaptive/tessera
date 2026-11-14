//! `js_trim`: JavaScript's `String.prototype.trim`.

use crate::synthesis::js_code_binds_name::is_js_space;

/// `s` without JavaScript whitespace at either end (Rust's `trim` keeps U+FEFF and drops U+0085).
pub(super) fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}
