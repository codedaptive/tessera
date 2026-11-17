//! What a Python class's own body says one of its attributes holds.

use std::sync::LazyLock;

use ::regex::{Captures, Regex};
use ::resolve_base::context::ResolutionContext;
use ::shared::{Node, NodeKind};

use super::{
    python_annotation_evidence, python_bound_in_def, python_joined_value, python_lines, python_value_callees,
    python_value_evidence, PythonEvidence,
};

// The fork's patterns (name-matcher.ts:28291, :28297, :28330), JavaScript's ASCII `\w` as `[A-Za-z0-9_]`.
static DEF: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^(?:async\s+)?def\s").ok());
static HEADER_END: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\)\s*(?:->[^:]*)?:\s*$").ok());
static NAME: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").ok());

/// Whether `owner`'s own body mentions `attr`, and the evidence of every statement there that assigns it (fork
/// `pythonAttrStatements` and `pythonAttrStatementsUncached`, name-matcher.ts:28248-28262 and :28264-28338, without
/// the memo). The body is read from `python_lines` (an unreadable file mentions nothing), lines of nested classes
/// skipped. At the body's indent a class-level `attr = v` / `attr: T` counts; deeper, `self.attr` or `cls.attr`
/// with `= v` or `: T`. An annotation is `python_annotation_evidence`; a value is joined with its continuation lines
/// and read by `python_value_evidence`, with the enclosing method's signature inside a method, and a class-level
/// `Type` marked `class_level`. Any such statement is a mention, typed or not: it shadows every base. No evidence
/// from a statement inside a def nested in a method (a callback), nor from a value inside a method whose callee or
/// bare name the method rebinds first (`python_bound_in_def`).
pub(crate) fn python_attr_statements(owner: &Node, attr: &str, ctx: &dyn ResolutionContext) -> (bool, Vec<PythonEvidence>) {
    let Some(lines) = python_lines(ctx, &owner.file_path) else {
        return (false, Vec::new());
    };
    let (start, end) = (owner.start_line as usize, owner.end_line as usize);
    let nested: Vec<(usize, usize)> = ctx
        .get_nodes_in_file(&owner.file_path)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && n.id != owner.id && n.start_line > owner.start_line && n.end_line <= owner.end_line)
        .map(|n| (n.start_line as usize, n.end_line as usize))
        .collect();
    let a = ::regex::escape(attr);
    let class_level = Regex::new(&format!(r"^{a}\s*(?::\s*([^=]+?))?\s*(?:=\s*(.+?))?\s*$")).ok();
    // The fork's `=(?!=)\s*(.+?)` without look-ahead: on trimmed text the value either follows whitespace or opens
    // with a character that is neither `=` nor whitespace.
    let via_self = Regex::new(&format!(
        r"(?-u:\b)(?:self|cls)\.{a}\s*(?::\s*([^=]+?))?\s*(?:=(?:\s+(.+?)|([^=\s].*?)))?\s*$"
    ))
    .ok();
    let indent = |l: &str| l.len() - l.trim_start().len();
    let is = |re: &LazyLock<Option<Regex>>, t: &str| re.as_ref().is_some_and(|re| re.is_match(t));
    let mut body_indent: Option<usize> = None;
    let mut signature: Option<String> = None;
    let mut def_start: Option<usize> = None;
    let mut nested_def_indent: Option<usize> = None;
    let mut mentioned = false;
    let mut evidence = Vec::new();
    let mut ln = start + 1;
    while ln <= end {
        let line = lines.get(ln - 1).map_or("", String::as_str);
        if line.trim().is_empty() || nested.iter().any(|&(s, e)| ln >= s && ln <= e) {
            ln += 1;
            continue;
        }
        let body = *body_indent.get_or_insert(indent(line));
        let text = line.trim();
        if is(&DEF, text) && indent(line) == body {
            // The enclosing method's signature, possibly over several lines; a def nested in a method is not one.
            def_start = Some(ln);
            nested_def_indent = None;
            let mut sig = text.to_string();
            let mut k = ln;
            while k < end && !is(&HEADER_END, &sig) {
                sig.push(' ');
                sig.push_str(lines.get(k).map_or("", |l| l.trim()));
                k += 1;
            }
            signature = Some(sig);
            ln += 1;
            continue;
        }
        if nested_def_indent.is_some_and(|d| indent(line) <= d) {
            nested_def_indent = None;
        }
        if nested_def_indent.is_none() && is(&DEF, text) && indent(line) > body {
            nested_def_indent = Some(indent(line));
            ln += 1;
            continue;
        }
        let re = if indent(line) == body { &class_level } else { &via_self };
        let Some(m) = re.as_ref().and_then(|re| re.captures(text)) else {
            ln += 1;
            continue;
        };
        let annotation = m.get(1).map(|g| g.as_str().to_string());
        let mut value = value_of(&m);
        if annotation.is_none() && value.is_none() {
            ln += 1;
            continue;
        }
        mentioned = true;
        // A callback's `self.x = c` reads that def's own names: it shadows a base but says nothing usable here.
        if nested_def_indent.is_some_and(|d| indent(line) > d) {
            ln += 1;
            continue;
        }
        let in_def = indent(line) != body && def_start.is_some();
        let at = ln;
        if let (None, Some(first)) = (&annotation, &value) {
            let (text, last) = python_joined_value(&lines, ln, first, end);
            value = Some(text);
            ln = last;
        }
        ln += 1;
        if let (None, Some(v), true, Some(def)) = (&annotation, &value, in_def, def_start) {
            if rebound(&lines, def, at, v.trim()) {
                continue;
            }
        }
        let ev = match (&annotation, &value) {
            (Some(t), _) => python_annotation_evidence(t),
            (None, Some(v)) => python_value_evidence(v, signature.as_deref().filter(|_| in_def)),
            (None, None) => None,
        };
        evidence.extend(ev.map(|ev| match ev {
            PythonEvidence::Type { name, .. } if annotation.is_none() && !in_def => PythonEvidence::Type { name, class_level: true },
            other => other,
        }));
    }
    (mentioned, evidence)
}

/// The assigned value of a `self.attr` / class-level match: group 2, or group 3 of `via_self`'s second spelling.
fn value_of(m: &Captures) -> Option<String> {
    m.get(2).or_else(|| m.get(3)).map(|g| g.as_str().to_string())
}

/// Whether the method from `def` rebinds, before line `at`, a callee the value reads or the bare name it is.
fn rebound(lines: &[String], def: usize, at: usize, v: &str) -> bool {
    python_value_callees(v)
        .iter()
        .any(|c| python_bound_in_def(lines, def, at, c.split('.').next().unwrap_or(c), true))
        || (NAME.as_ref().is_some_and(|re| re.is_match(v)) && python_bound_in_def(lines, def, at, v, false))
}
