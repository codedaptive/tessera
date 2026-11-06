//! `rust_receiver_matcher`: the fork's two shared Rust receiver patterns, in declaration-pattern order.

use regex::Regex;

/// Tries constructed `let` before annotation/parameter, reading only the capitalized head, not binding identity.
/// Match fork name-matcher.ts:20264 literally: an unannotated binding has no whitespace before `=`.
pub(crate) fn rust_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let r = regex::escape(receiver);
    let constructed = Regex::new(&format!(
        r"(?-u:\b)let\s+(?:mut\s+)?{r}(?-u:\b)(?:\s*:[^=]+)?=\s*&?(?:mut\s+)?([A-Z][A-Za-z0-9_]*)"
    ))
    .ok()?;
    let annotated = Regex::new(&format!(
        r"(?-u:\b){r}\s*:\s*&?(?:mut\s+)?([A-Z][A-Za-z0-9_]*)"
    ))
    .ok()?;
    Some(move |line: &str| {
        [&constructed, &annotated]
            .iter()
            .filter_map(|pattern| pattern.captures(line).map(|c| c[1].to_string()))
            .collect()
    })
}
