//! The statement-level lines of a Python `def`.

use std::sync::LazyLock;

use ::regex::Regex;

use super::{python_blank_string_contents, PythonDefStatement};

// The fork's patterns (name-matcher.ts:28137, :28160), JavaScript's ASCII `\w` as `[A-Za-z0-9_]`.
static HEADER_END: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\)\s*(?:->[^:]*)?:\s*$").ok());
static NESTED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:async\s+)?(?:def|class)\s+([A-Za-z0-9_]+)").ok());

/// The header of the `def` on 1-based line `def_line` and its statement-level body lines before line `upto` (fork
/// `pythonDefStatements`, name-matcher.ts:28128-28169). The header is each of its lines trimmed, each after a space,
/// up to the line ending `):` or `) -> T:`. A body line is skipped when blank, when it continues a bracket or a
/// trailing `\` of an earlier line (strings blanked), or when it sits inside a nested `def` or `class`, whose header
/// line is reported with its name as `nested`. Every other line gives its statements: strings blanked, split on
/// `;`, trimmed, empty ones dropped.
pub(crate) fn python_def_statements(lines: &[String], def_line: usize, upto: usize) -> (String, Vec<PythonDefStatement>) {
    let mut header = String::new();
    let mut ln = def_line;
    while ln <= upto && ln <= lines.len() {
        header.push(' ');
        header.push_str(line_at(lines, ln).trim());
        if HEADER_END.as_ref().is_some_and(|re| re.is_match(&header)) {
            break;
        }
        ln += 1;
    }
    let indent = |l: &str| l.len() - l.trim_start().len();
    let mut body = Vec::new();
    let mut depth = 0usize;
    let mut continued = false;
    let mut nested_indent: Option<usize> = None;
    for k in ln + 1..upto {
        let raw = line_at(lines, k);
        if raw.trim().is_empty() {
            continue;
        }
        let blanked = python_blank_string_contents(raw);
        let inside = depth > 0 || continued;
        for c in blanked.chars() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        continued = blanked.trim_end().ends_with('\\');
        if inside {
            continue;
        }
        if let Some(outer) = nested_indent {
            if indent(raw) > outer {
                continue;
            }
            nested_indent = None;
        }
        let text = blanked.trim();
        if let Some(name) = NESTED.as_ref().and_then(|re| re.captures(text)).and_then(|c| c.get(1)) {
            nested_indent = Some(indent(raw));
            body.push(PythonDefStatement { line: k, statements: Vec::new(), nested: Some(name.as_str().to_string()) });
            continue;
        }
        let statements = text.split(';').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect();
        body.push(PythonDefStatement { line: k, statements, nested: None });
    }
    (header, body)
}

/// The text of 1-based line `ln`, empty past the end (the fork's `lines[ln - 1] ?? ''`).
fn line_at(lines: &[String], ln: usize) -> &str {
    ln.checked_sub(1).and_then(|i| lines.get(i)).map_or("", String::as_str)
}
