//! How one Python function itself binds a name.

use std::sync::LazyLock;

use ::regex::Regex;
use crate::context::ResolutionContext;
use ::shared::Node;

use super::{python_import_binds, python_param_names, python_statement_binds, PythonReceiverBinding};
use crate::python::text::{python_blank_string_contents, python_bracket_depth};
use crate::python::module_scope::python_member_lines;

// The fork's patterns (name-matcher.ts:863, 874, 921), JavaScript's ASCII `\w` and `\b` as `[A-Za-z0-9_]`, `(?-u:\b)`.
/// Fork `^(?:async\s+)?(?:def|class)\s+(\w+)`: a nested definition's header.
static NESTED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:async\s+)?(?:def|class)\s+([A-Za-z0-9_]+)").ok());
/// Fork `\bdef\s+\w+\s*(?:\[[^\]]*\]\s*)?\(`: the open of a `def`'s parameter list, type parameters skipped.
static DEF_OPEN: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)def\s+[A-Za-z0-9_]+\s*(?:\[[^\]]*\]\s*)?\(").ok());
/// Fork `^global\s+(.+)$`.
static GLOBAL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^global\s+(.+)$").ok());

/// How the function `scope` itself binds `name` (fork `pythonScopeBinding`, name-matcher.ts:800-817); `None` when
/// it does not, and an enclosing scope decides. A `global name` statement gives `Module`; a parameter or a nested
/// `def` or `class` of that name gives `Local`; then its statements in order: one binding the name other than by an
/// import (`python_statement_binds`) gives `Local`, and the imports binding it give their binding, two that disagree
/// `Local` (which one is read depends on the path the function took).
pub fn python_scope_binding(
    scope: &Node,
    name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<PythonReceiverBinding> {
    let text = scope_text(scope, ctx);
    if text.statements.iter().any(|st| declares_global(st, name)) {
        return Some(PythonReceiverBinding::Module);
    }
    if text.params.iter().chain(&text.nested).any(|p| p == name) {
        return Some(PythonReceiverBinding::Local);
    }
    let mut imported: Option<PythonReceiverBinding> = None;
    for st in &text.statements {
        match python_import_binds(st, name) {
            None if python_statement_binds(st, name) => return Some(PythonReceiverBinding::Local),
            Some(Some(binding)) => {
                if imported.as_ref().is_some_and(|prior| *prior != binding) {
                    return Some(PythonReceiverBinding::Local);
                }
                imported = Some(binding);
            }
            _ => {}
        }
    }
    imported
}

/// A function's own text, as `scope_text` reads it.
struct ScopeText {
    params: Vec<String>,
    statements: Vec<String>,
    nested: Vec<String>,
}

/// The parameter names of `scope`, the statements of its own body (continuation lines joined with a space, strings
/// blanked, split on `;`), and the names its nested `def`s and `class`es bind, whose bodies are not its own (fork
/// `pythonScopeText`, name-matcher.ts:824-878). The first statement is the scope's header.
fn scope_text(scope: &Node, ctx: &dyn ResolutionContext) -> ScopeText {
    let lines = python_member_lines(&scope.file_path, ctx);
    let indent = |l: &str| l.chars().count() - l.trim_start().chars().count();
    let mut out = ScopeText { params: Vec::new(), statements: Vec::new(), nested: Vec::new() };
    let mut header: Option<String> = None;
    let mut current: Option<String> = None;
    let mut flush = |current: &mut Option<String>, out: &mut ScopeText| {
        let Some(text) = current.take() else { return };
        if header.is_none() {
            header = Some(text);
        } else {
            out.statements.extend(text.split(';').map(str::trim).filter(|s| !s.is_empty()).map(String::from));
        }
    };
    let (mut depth, mut continued, mut nested_indent) = (0, false, None);
    let last = (scope.end_line as usize).min(lines.len());
    for k in scope.start_line as usize..=last {
        let raw = k.checked_sub(1).and_then(|i| lines.get(i)).map_or("", String::as_str);
        let blanked = python_blank_string_contents(raw);
        let inside = depth > 0 || continued;
        depth = blanked.chars().fold(depth, |d, c| python_bracket_depth(c, d));
        continued = blanked.trim_end().ends_with('\\');
        let text = blanked.trim();
        let text = text.strip_suffix('\\').unwrap_or(text);
        if inside {
            if let Some(c) = current.as_mut() {
                c.push(' ');
                c.push_str(text);
            }
            continue;
        }
        if blanked.trim().is_empty() {
            continue;
        }
        flush(&mut current, &mut out);
        if let Some(n) = nested_indent {
            if indent(raw) > n {
                continue;
            }
            nested_indent = None;
        }
        let def = (k != scope.start_line as usize)
            .then(|| NESTED.as_ref()?.captures(text))
            .flatten();
        if let Some(d) = def {
            out.nested.push(d[1].to_string());
            nested_indent = Some(indent(raw));
            continue;
        }
        current = Some(text.to_string());
    }
    flush(&mut current, &mut out);
    let head = header.unwrap_or_default();
    if let Some(open) = DEF_OPEN.as_ref().and_then(|re| re.find(&head)) {
        out.params = python_param_names(&head[open.end()..closing_paren(&head, open.end() - 1)]);
    }
    out
}

/// The index of the bracket closing the one at `open`, or the text's end (fork `pythonClosingParen`,
/// name-matcher.ts:881-892).
fn closing_paren(text: &str, open: usize) -> usize {
    let mut depth = 0i32;
    for (i, c) in text.bytes().enumerate().skip(open) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
    }
    text.len()
}

/// Whether `statement` is `global` naming `name` (fork `pythonDeclaresGlobal`, name-matcher.ts:920-923).
fn declares_global(statement: &str, name: &str) -> bool {
    GLOBAL
        .as_ref()
        .and_then(|re| re.captures(statement))
        .is_some_and(|c| c[1].split(',').any(|n| n.trim() == name))
}
