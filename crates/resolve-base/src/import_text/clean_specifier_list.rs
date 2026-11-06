//! `clean_specifier_list`: a captured `{ ... }` list without its comments.

use super::strip_js_comments::strip_js_comments;

/// The list with comments stripped, only when it holds a `/` (most do not): a comma in a comment must not split it.
pub(super) fn clean_specifier_list(list: &str) -> String {
    if list.contains('/') {
        strip_js_comments(list)
    } else {
        list.to_string()
    }
}
