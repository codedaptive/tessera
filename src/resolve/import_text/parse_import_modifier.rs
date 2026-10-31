//! `parse_import_modifier`: the `type`, `typeof` or `defer` that may follow `import`.

use super::is_id_continue::is_id_continue;
use super::is_id_start::is_id_start;
use super::skip_whitespace::skip_whitespace;

/// Whether `from` at `i` is the word `from` (not followed by an identifier character).
fn is_from_word(s: &str, i: usize) -> bool {
    s[i..]
        .strip_prefix("from")
        .is_some_and(|rest| !rest.chars().next().is_some_and(is_id_continue))
}

/// The positions after a modifier at `i`, best first. The modifier (`typeof`, `type`, `defer`) is followed directly
/// by `{` or `*` (whitespace allowed), or by whitespace and a name that is not `from`: `import type from '...'` (any
/// spacing) is a default import NAMED `type`, which is why that form gives no position.
pub(super) fn parse_import_modifier(s: &str, i: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for word in ["typeof", "type", "defer"] {
        let Some(rest) = s[i..].strip_prefix(word) else {
            continue;
        };
        let at = s.len() - rest.len();
        let after = skip_whitespace(s, at);
        if s[after..].starts_with(['{', '*']) {
            out.push(after);
        } else if after > at
            && !is_from_word(s, after)
            && s[after..].chars().next().is_some_and(is_id_start)
        {
            out.push(after);
        }
    }
    out
}
