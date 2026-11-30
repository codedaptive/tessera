//! `has_match`: whether a pattern matches a text.

use ::resolve_base::cached_regex::cached_regex;

/// Whether `pattern` matches `text`, compiled once per thread through `cached_regex`; a pattern that does not compile
/// matches nothing.
pub(super) fn has_match(pattern: &str, text: &str) -> bool {
    cached_regex(pattern).is_some_and(|re| re.is_match(text))
}
