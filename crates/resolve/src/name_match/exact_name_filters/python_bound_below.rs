//! `python_bound_below`: from which line a Python function, or its module, binds a name itself.

use std::collections::HashMap;
use std::sync::LazyLock;

use ::shared::Node;
use regex::Regex;

// Fork `name-matcher.ts:4862`: the line that ends a signature. A compile error ends none.
static SIGNATURE_END: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\)\s*(?:->[^:]*)?:\s*(?:#.*)?$"));

/// The fork's binding patterns for one name (`name-matcher.ts:4852-4854`, `4879`), JavaScript's ASCII `\w` and `\b`
/// written out and its `=(?!=)` as `=(?:[^=]|$)`, the same test for a match anywhere on a line.
struct Patterns {
    assigns: Regex,
    targets: Regex,
    params: Regex,
    top: Regex,
}

impl Patterns {
    fn of(name: &str) -> Option<Self> {
        let n = regex::escape(name);
        let w = "A-Za-z0-9_";
        let b = r"(?-u:\b)";
        Some(Self {
            assigns: Regex::new(&format!(
                r"^\s*(?:[{w}\s,*()\[\]]*,\s*)?\(?\*?{n}\)?\s*(?:,[{w}\s,*()\[\]]*)?(?::[^=]+)?=(?:[^=]|$)"
            ))
            .ok()?,
            targets: Regex::new(&format!(
                r"{b}for\s+[{w}\s,()]*{b}{n}{b}[{w}\s,()]*\s+in{b}|{b}as\s+{n}{b}"
            ))
            .ok()?,
            params: Regex::new(&format!(r"[(,]\s*\*{{0,2}}{n}\s*(?:[:=,)]|$)")).ok()?,
            top: Regex::new(&format!(r"^(?:[{w},\s]*,\s*)?{n}\s*(?:,[{w}\s,]*)?(?::[^=]+)?=(?:[^=]|$)")).ok()?,
        })
    }
}

/// The 0-based line below which `name` is bound in `func`, or in the module when no function holds the reference
/// (fork `pythonBoundBelow`, `name-matcher.ts:4841-4884`): `Some(-1)` for everywhere, `None` for nowhere (the fork's
/// `Infinity`). A name `from_imports` holds is the import's, bound nowhere. In `func`: a parameter (its signature
/// read up to the line ending in `):`, at most 21 lines) binds everywhere; else the first body line that assigns it
/// at a statement start (`starts`; a line inside a call's arguments is not an assignment), or binds it as a `for` or
/// `as` target on any line. A module-level assignment (`x = ...`, `a, x = ...`, `x: T = ...`, matched on every line,
/// indented ones included, as the fork does) binds everywhere. `code_lines` are the file's comment-stripped lines.
pub(crate) fn python_bound_below(
    name: &str,
    func: Option<&Node>,
    code_lines: &[String],
    starts: &[bool],
    from_imports: &HashMap<String, String>,
) -> Option<i64> {
    if from_imports.contains_key(name) {
        return None;
    }
    let patterns = Patterns::of(name)?;
    let below = func.and_then(|f| bound_in_function(&patterns, f, code_lines, starts));
    if below == Some(-1) || code_lines.iter().any(|line| patterns.top.is_match(line)) {
        return Some(-1);
    }
    below
}

/// Where `f` binds the name: `Some(-1)` for a parameter, else the body line of its first binding.
fn bound_in_function(patterns: &Patterns, f: &Node, lines: &[String], starts: &[bool]) -> Option<i64> {
    let first = usize::try_from(f.start_line).ok()?.saturating_sub(1);
    let stop = lines.len().min(first + 21);
    let mut at = first;
    let mut signature = String::new();
    while at < stop {
        signature.push_str(&lines[at]);
        if SIGNATURE_END.as_ref().is_ok_and(|end| end.is_match(&lines[at])) {
            break;
        }
        at += 1;
    }
    let from_paren = signature.find('(').map_or("", |open| &signature[open..]);
    if patterns.params.is_match(from_paren) {
        return Some(-1);
    }
    let end = usize::try_from(f.end_line).ok()?;
    (at + 1..end).find_map(|line| {
        let text = lines.get(line).map_or("", String::as_str);
        let assigns = starts.get(line) != Some(&false) && patterns.assigns.is_match(text);
        (assigns || patterns.targets.is_match(text)).then(|| i64::try_from(line).ok()).flatten()
    })
}
