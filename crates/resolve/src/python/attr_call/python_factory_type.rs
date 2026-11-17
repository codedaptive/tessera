//! The type a Python factory call produces.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Node, NodeKind};

use super::{
    python_agree, python_annotation_evidence, python_blank_string_contents, python_bound_in_def, python_class_named,
    python_evidence_class, python_find_method, python_joined_value, python_lines, python_value_callees,
    python_value_evidence, PythonDefKind, PythonEvidence, PythonTypeAnswer,
};

/// The factory depth past which nothing is read: a factory returning a factory's result is followed three deep.
const MAX_DEPTH: usize = 3;

// The fork's patterns (name-matcher.ts:28636-28667), JavaScript's ASCII `\b` as `(?-u:\b)`.
static ASYNC_DEF: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^async\s+def(?-u:\b)").ok());
static RETURNS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"->\s*(.+)$").ok());
static SELF_TYPE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:typing(?:_extensions)?\.)?Self$").ok());
static DECORATOR: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*@").ok());
static CLASSMETHOD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"@classmethod(?-u:\b)").ok());
static YIELD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^yield(?-u:\b)|[=(\s]yield(?-u:\b)").ok());
static RETURN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?:^|[:;]\s*)return(?-u:\b)\s*").ok());

/// The type the factory `callee` produces when called from `from_file` (fork `pythonFactoryType` and
/// `pythonFactoryTypeUncached`, name-matcher.ts:28587-28607 and :28609-28682, without the memo). Past depth 3,
/// `Unknown`. `Recv.f` with a capitalised `Recv` is method `f` on that class (`python_find_method`); else the callee
/// is a module-level function (`python_class_named`). Unknown when not found, its file unreadable, or `async` while
/// not `awaited` (or the reverse). A `-> T` annotation decides: `Runtime`, `Self` (the receiver class), or the class
/// `T` names. Else every `return` outside nested scopes (a compound header or `;` may precede it), its value joined
/// over continuation lines, must give evidence (`python_value_evidence`) through no callee the function rebinds
/// first, and the answers must agree; `return` and `return None` are skipped, a `yield` makes it a generator
/// (`Unknown`). `cls(...)` in a classmethod is the receiver class. The callee's file goes into `read`.
pub(crate) fn python_factory_type(
    callee: &str,
    awaited: bool,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
    depth: usize,
) -> PythonTypeAnswer {
    if depth > MAX_DEPTH {
        return PythonTypeAnswer::Unknown;
    }
    let is = |re: &LazyLock<Option<Regex>>, t: &str| re.as_ref().is_some_and(|re| re.is_match(t));
    let segs: Vec<&str> = callee.split('.').collect();
    let (fname, prefix) = (segs[segs.len() - 1], segs[..segs.len() - 1].join("."));
    let mut receiver: Option<Node> = None;
    let found = if !prefix.is_empty() && segs[segs.len() - 2].starts_with(|c: char| c.is_ascii_uppercase()) {
        receiver = python_class_named(&prefix, from_file, ctx, PythonDefKind::Class);
        receiver.as_ref().and_then(|r| python_find_method(r, fname, ctx, read)).map(|(m, _)| m)
    } else {
        python_class_named(callee, from_file, ctx, PythonDefKind::Function)
    };
    let Some(f) = found else {
        return PythonTypeAnswer::Unknown;
    };
    read.insert(f.file_path.clone());
    let Some(lines) = python_lines(ctx, &f.file_path) else {
        return PythonTypeAnswer::Unknown;
    };
    let (start, end) = (f.start_line as usize, f.end_line as usize);
    let line = |ln: usize| ln.checked_sub(1).and_then(|i| lines.get(i)).map_or("", String::as_str);
    if is(&ASYNC_DEF, line(start).trim()) != awaited {
        return PythonTypeAnswer::Unknown;
    }
    let returns = f.signature.as_deref().and_then(|s| RETURNS.as_ref()?.captures(s)?.get(1));
    if let Some(annotation) = returns {
        return match python_annotation_evidence(annotation.as_str()) {
            Some(PythonEvidence::Runtime) => PythonTypeAnswer::Runtime,
            Some(PythonEvidence::Type { name, .. }) if is(&SELF_TYPE, &name) => {
                receiver.map_or(PythonTypeAnswer::Unknown, PythonTypeAnswer::Class)
            }
            Some(PythonEvidence::Type { name, .. }) => {
                python_class_named(&name, &f.file_path, ctx, PythonDefKind::Class)
                    .map_or(PythonTypeAnswer::Unknown, PythonTypeAnswer::Class)
            }
            _ => PythonTypeAnswer::Unknown,
        };
    }
    let nested: Vec<(usize, usize)> = ctx
        .get_nodes_in_file(&f.file_path)
        .into_iter()
        .filter(|n| n.id != f.id && n.start_line > f.start_line && n.end_line <= f.end_line)
        .filter(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method | NodeKind::Class))
        .map(|n| (n.start_line as usize, n.end_line as usize))
        .collect();
    let decorated: String = (1..start).rev().map(line).take_while(|l| is(&DECORATOR, l)).collect();
    let cls_is = receiver.as_ref().filter(|_| is(&CLASSMETHOD, &decorated));
    let mut answers = Vec::new();
    let mut ln = start + 1;
    while ln <= end {
        let at = ln;
        ln += 1;
        if nested.iter().any(|&(s, e)| at >= s && at <= e) {
            continue;
        }
        let text = line(at).trim();
        // Keywords are read with string contents blanked: `log("note: return x")` is no statement.
        let code = python_blank_string_contents(text);
        if is(&YIELD, &code) {
            return PythonTypeAnswer::Unknown;
        }
        let Some(ret) = RETURN.as_ref().and_then(|re| re.find(&code)) else {
            continue;
        };
        let after: String = text.chars().skip(code[..ret.end()].chars().count()).collect();
        let (joined, last) = python_joined_value(&lines, at, &after, end);
        ln = last + 1;
        let expr = joined.trim();
        if expr.is_empty() || expr == "None" {
            continue;
        }
        let Some(ev) = python_value_evidence(expr, None) else {
            return PythonTypeAnswer::Unknown;
        };
        let rebinds = |c: &String| c != "cls" && python_bound_in_def(&lines, start, at, c.split('.').next().unwrap_or(c), true);
        if python_value_callees(expr).iter().any(rebinds) {
            return PythonTypeAnswer::Unknown;
        }
        answers.push(python_evidence_class(&ev, &f.file_path, ctx, read, depth + 1, cls_is));
    }
    python_agree(&answers)
}
