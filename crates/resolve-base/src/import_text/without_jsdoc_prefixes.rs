//! `without_jsdoc_prefixes`: a multi-line JSDoc `@import { ... }` list without its ` * ` line prefixes.

/// Removes, from the start of each line, whitespace and a `*` that does not begin `*/`.
pub(super) fn without_jsdoc_prefixes(list: &str) -> String {
    let lines: Vec<String> = list
        .split('\n')
        .map(|line| {
            let body = line.trim_start_matches([' ', '\t']);
            match body.strip_prefix('*') {
                Some(rest) if !rest.starts_with('/') => rest.to_string(),
                _ => line.to_string(),
            }
        })
        .collect();
    lines.join("\n")
}
