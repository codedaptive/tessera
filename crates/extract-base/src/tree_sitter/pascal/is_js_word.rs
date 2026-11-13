//! The fork's `/^\w+$/` on a Pascal method name (tree-sitter.ts:9486, 9622).

/// Whether `text` is one or more of JavaScript's `\w` (an ASCII letter, digit or `_`).
pub(crate) fn is_js_word(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
