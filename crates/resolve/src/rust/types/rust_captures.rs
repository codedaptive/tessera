//! `rust_captures`: owned captures of a source-reader regex, compiled through the crate's shared regex cache.

use crate::cached_regex::cached_regex;

/// Captures, including the full match, with unmatched optional groups represented by empty text. Method names enter
/// some patterns; `pattern` compiles through `cached_regex`, whose per-thread budget bounds retention as more names are
/// seen. `None` when `pattern` does not compile or does not match.
pub(crate) fn rust_captures(pattern: &str, text: &str) -> Option<Vec<String>> {
    Some(
        cached_regex(pattern)?
            .captures(text)?
            .iter()
            .map(|m| m.map_or(String::new(), |m| m.as_str().to_string()))
            .collect(),
    )
}
