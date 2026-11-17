//! The top-level shape of a Python expression.

use super::PythonExprOpen;

/// The top-level shape of an expression and whether it is complete (fork `pythonExprScan`,
/// name-matcher.ts:27936-27963). A string literal reads `S` (its `r`/`b`/`f`/`u` prefix, up to two letters, dropped)
/// and everything inside brackets is dropped, the outermost brackets kept: `Client(a, f(b))` is `Client()`,
/// `Pool().acquire()` stays itself. Whitespace runs collapse to one space and the shape is trimmed. No shape
/// (`None`) with `Continues` for a bracket or triple-quoted string still open or a trailing `\`; with `Broken` for a
/// single-quoted string left open or a closing bracket never opened. A backslash inside a string skips the next
/// character.
pub(crate) fn python_expr_scan(raw: &str) -> (Option<String>, PythonExprOpen) {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::new();
    let mut depth: i32 = 0;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' {
            let close = if starts_with(&chars, i, &[c, c, c]) { 3 } else { 1 };
            let quote = vec![c; close];
            let mut j = i + close;
            while j < chars.len() && !starts_with(&chars, j, &quote) {
                j += if chars[j] == '\\' { 2 } else { 1 };
            }
            if j >= chars.len() {
                let open = if close == 3 { PythonExprOpen::Continues } else { PythonExprOpen::Broken };
                return (None, open);
            }
            if depth == 0 {
                drop_string_prefix(&mut out);
                out.push('S');
            }
            i = j + close;
            continue;
        }
        if matches!(c, '(' | '[' | '{') {
            if depth == 0 {
                out.push(c);
            }
            depth += 1;
        } else if matches!(c, ')' | ']' | '}') {
            depth -= 1;
            if depth < 0 {
                return (None, PythonExprOpen::Broken);
            }
            if depth == 0 {
                out.push(c);
            }
        } else if depth == 0 {
            out.push(c);
        }
        i += 1;
    }
    let shape = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if depth > 0 || shape.ends_with('\\') {
        return (None, PythonExprOpen::Continues);
    }
    (Some(shape), PythonExprOpen::Closed)
}

fn starts_with(chars: &[char], at: usize, prefix: &[char]) -> bool {
    chars.get(at..at + prefix.len()) == Some(prefix)
}

/// The fork's `replace(/[rbfuRBFU]{1,2}$/, '')`: up to two trailing string-prefix letters dropped.
fn drop_string_prefix(out: &mut String) {
    for _ in 0..2 {
        if !out.ends_with(['r', 'b', 'f', 'u', 'R', 'B', 'F', 'U']) {
            return;
        }
        out.pop();
    }
}
