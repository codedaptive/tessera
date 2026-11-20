//! The statement-level lines of a Python `def`.

use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::python::text::{python_blank_string_contents, python_bracket_depth};

use super::{python_indent, python_line_at, PythonDefStatement, PYTHON_HEADER_END};

/// Fork `^(?:async\s+)?(?:def|class)\s+(\w+)` (name-matcher.ts:28160), `\w` ASCII.
static NESTED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:async\s+)?(?:def|class)\s+([A-Za-z0-9_]+)").ok());

/// The header of the `def` on 1-based line `def_line` and its statement-level body lines before line `upto` (fork
/// `pythonDefStatements`, name-matcher.ts:28128-28169). The header is each of its lines trimmed, each after a space,
/// up to the line ending `):` or `) -> T:`. A body line is skipped when blank, when it continues a bracket or a
/// trailing `\` of an earlier line (strings blanked), or when it sits inside a nested `def` or `class`, whose header
/// line is reported with its name as `nested`. Every other line gives its statements: strings blanked, split on
/// `;`, trimmed, empty ones dropped.
pub(crate) fn python_def_statements(lines: &[String], def_line: usize, upto: usize) -> (String, Vec<PythonDefStatement>) {
    let (header, header_end) = def_header(lines, def_line, upto);
    let mut body = Vec::new();
    let mut depth = 0;
    let mut continued = false;
    let mut nested_indent: Option<usize> = None;
    for k in header_end + 1..upto {
        let raw = python_line_at(lines, k);
        if raw.trim().is_empty() {
            continue;
        }
        let blanked = python_blank_string_contents(raw);
        let inside = depth > 0 || continued;
        depth = blanked.chars().fold(depth, |d, c| python_bracket_depth(c, d));
        continued = blanked.trim_end().ends_with('\\');
        if inside || in_nested(&mut nested_indent, python_indent(raw)) {
            continue;
        }
        let text = blanked.trim();
        let nested = NESTED.as_ref().and_then(|re| re.captures(text)).and_then(|c| c.get(1));
        let statement = match nested {
            Some(name) => {
                nested_indent = Some(python_indent(raw));
                PythonDefStatement { line: k, statements: Vec::new(), nested: Some(name.as_str().to_string()) }
            }
            None => PythonDefStatement { line: k, statements: statements(text), nested: None },
        };
        body.push(statement);
    }
    (header, body)
}

/// The header text from `def_line` and the line it ends on (fork name-matcher.ts:28133-28138): each line trimmed
/// after a space until the text ends `):` or `) -> T:`, or `upto` or the last line is passed.
fn def_header(lines: &[String], def_line: usize, upto: usize) -> (String, usize) {
    let mut header = String::new();
    let mut ln = def_line;
    while ln <= upto && ln <= lines.len() {
        header.push(' ');
        header.push_str(python_line_at(lines, ln).trim());
        if PYTHON_HEADER_END.as_ref().is_some_and(|re| re.is_match(&header)) {
            break;
        }
        ln += 1;
    }
    (header, ln)
}

/// Whether a line at `indent` lies inside the nested `def`/`class` begun at `nested_indent`; a line at or left of
/// it ends that scope (fork name-matcher.ts:28155-28158).
fn in_nested(nested_indent: &mut Option<usize>, indent: usize) -> bool {
    if nested_indent.is_some_and(|outer| indent > outer) {
        return true;
    }
    *nested_indent = None;
    false
}

/// A line's statements: split on `;`, trimmed, empty ones dropped.
fn statements(text: &str) -> Vec<String> {
    text.split(';').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect()
}
