//! The assignment targets of one Python statement.

use std::sync::LazyLock;

use ::regex::Regex;

// The fork's patterns (name-matcher.ts:28097, :28111), JavaScript's ASCII `\b` as `(?-u:\b)`. The fork's
// look-ahead `:(?!=)` is checked by hand after the match.
static COMPOUND: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:(?:el)?if|while|else|try|finally|except|with|for)(?-u:\b)[^:]*:").ok()
});
static LAMBDA: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?-u:\b)lambda(?-u:\b)").ok());

/// The assignment targets of one statement, strings already blanked (fork `pythonAssignTargets`,
/// name-matcher.ts:28096-28118): `a, (b, c) = …` gives `a, (b, c)`, `x: T = …` gives `x`, `x += …` gives `x`,
/// `a = b = …` gives `a` and `b`; a one-line compound header (`if c: x = …`) is dropped first. Only a `=` at bracket
/// depth 0 splits; `==`, `!=`, `<=`, `>=` and the walrus do not, and a segment holding `lambda` ends the scan.
pub(crate) fn python_assign_targets(statement: &str) -> Vec<String> {
    let header = COMPOUND
        .as_ref()
        .and_then(|re| re.find(statement))
        .filter(|m| !statement[m.end()..].starts_with('='))
        .map_or(0, |m| m.end());
    let stmt = &statement[header..];
    let b = stmt.as_bytes();
    let mut targets = Vec::new();
    let mut depth = 0usize;
    let mut from = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'=' if depth == 0 => {
                if b.get(i + 1) == Some(&b'=') {
                    i += 2;
                    continue;
                }
                let prev = if i > 0 { b[i - 1] } else { 0 };
                let before_prev = if i > 1 { b[i - 2] } else { 0 };
                let compares = (prev == b'<' || prev == b'>') && before_prev != prev;
                if prev != b'!' && prev != b':' && !compares {
                    let seg = &stmt[from..i];
                    if LAMBDA.as_ref().is_some_and(|re| re.is_match(seg)) {
                        break;
                    }
                    let seg = strip_operator(seg);
                    targets.push(seg.split(':').next().unwrap_or("").trim().to_string());
                    from = i + 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    targets
}

/// The fork's `replace(/(?:\*\*|\/\/|>>|<<|[-+*/%&|^@])$/, '')`: an augmented assignment's operator dropped.
fn strip_operator(seg: &str) -> &str {
    ["**", "//", ">>", "<<"]
        .iter()
        .find_map(|op| seg.strip_suffix(op))
        .or_else(|| seg.strip_suffix(['-', '+', '*', '/', '%', '&', '|', '^', '@']))
        .unwrap_or(seg)
}
