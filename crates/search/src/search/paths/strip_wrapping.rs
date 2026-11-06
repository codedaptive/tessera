//! `strip_wrapping`: the fork's `stripWrapping` (query-paths.ts).

use std::sync::OnceLock;

use regex::Regex;

use super::line_span::line_span;

/// `token` without the prose punctuation around it, and the line span of a trailing line reference.
///
/// Leading quotes, backticks and `<` always strip; a leading `(`, `[` or `{` strips only when the token has no
/// closer for it, so `(protected)` and `[id]` segments survive. Trailing quotes, backticks, `>` and `. , ; ! ?`
/// always strip, and a trailing `)`, `]` or `}` only without its opener. Then a trailing `:N`, `:N-M`, `#LN` or
/// `#LN-LM` is split off: the file is what resolves, the lines are what the agent wants from it (None when they
/// are no line numbers).
pub(super) fn strip_wrapping(token: &str) -> (&str, Option<(u32, u32)>) {
    static LINE_REF: OnceLock<Regex> = OnceLock::new();
    let mut s = token;
    while let Some(first) = s.chars().next() {
        let strip = match first {
            '\'' | '"' | '`' | '<' => true,
            '(' => !s.contains(')'),
            '[' => !s.contains(']'),
            '{' => !s.contains('}'),
            _ => false,
        };
        if !strip {
            break;
        }
        s = &s[1..];
    }
    while let Some(last) = s.chars().next_back() {
        let strip = match last {
            '\'' | '"' | '`' | '>' | '.' | ',' | ';' | '!' | '?' => true,
            ')' => !s.contains('('),
            ']' => !s.contains('['),
            '}' => !s.contains('{'),
            _ => false,
        };
        if !strip {
            break;
        }
        s = &s[..s.len() - 1];
    }
    let line_ref = LINE_REF.get_or_init(|| {
        Regex::new(r"(?::([0-9]+)(?:-([0-9]+))?|#L([0-9]+)(?:-L?([0-9]+))?)$").expect("valid regex")
    });
    let Some(caps) = line_ref.captures(s) else {
        return (s, None);
    };
    let at = caps.get(0).map_or(s.len(), |m| m.start());
    let lines = match caps.get(1) {
        Some(a) => line_span(a.as_str(), caps.get(2).map(|m| m.as_str())),
        None => line_span(&caps[3], caps.get(4).map(|m| m.as_str())),
    };
    (&s[..at], lines)
}
