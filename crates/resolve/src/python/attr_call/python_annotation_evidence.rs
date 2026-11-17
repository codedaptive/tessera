//! The type a Python annotation names.

use std::sync::LazyLock;

use ::regex::Regex;

use super::{PythonEvidence, PYTHON_RUNTIME_TYPES};

// The fork's patterns (name-matcher.ts:27913-27916, :27922), JavaScript's ASCII `\w` as `[A-Za-z0-9_]`.
static OPTIONAL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:typing\.)?Optional\s*\[\s*(.+)\s*\]$").ok());
static UNION_NONE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:typing\.)?Union\s*\[\s*([^,\]]+?)\s*,\s*None\s*\]$").ok());
static OR_NONE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^(.+?)\s*\|\s*None$").ok());
static NONE_OR: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^None\s*\|\s*(.+)$").ok());
static DOTTED_NAME: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_.]*$").ok());

/// The type an annotation names (fork `pythonAnnotationEvidence`, name-matcher.ts:27910-27924): quotes and up to
/// four layers of `Optional[T]`, `Union[T, None]`, `T | None` and `None | T` are peeled off; a head (before `[`,
/// without `typing.`) in `PYTHON_RUNTIME_TYPES` is `Runtime` (`list`, `List[C]`); a generic, anything but a dotted
/// name, and `Any` are `None`; else `Type` of the name as written (`Client`, `models.Client`).
pub(crate) fn python_annotation_evidence(raw: &str) -> Option<PythonEvidence> {
    let mut t = unquote(raw.trim()).trim().to_string();
    for _ in 0..4 {
        if t.is_empty() {
            break;
        }
        let Some(inner) = [&OPTIONAL, &UNION_NONE, &OR_NONE, &NONE_OR]
            .into_iter()
            .filter_map(|re| re.as_ref()?.captures(&t))
            .find_map(|c| c.get(1).map(|m| m.as_str().to_string()))
        else {
            break;
        };
        t = unquote(inner.trim()).trim().to_string();
    }
    let head = t.split('[').next().unwrap_or("").trim();
    let head = head.strip_prefix("typing.").unwrap_or(head);
    if PYTHON_RUNTIME_TYPES.contains(&head) {
        return Some(PythonEvidence::Runtime);
    }
    let dotted = DOTTED_NAME.as_ref().is_some_and(|re| re.is_match(&t));
    if t.contains('[') || !dotted || head == "Any" {
        return None;
    }
    Some(PythonEvidence::Type { name: t, class_level: false })
}

/// The fork's `replace(/^['"]|['"]$/g, '')`: one leading and one trailing quote dropped.
fn unquote(s: &str) -> &str {
    let s = s.strip_prefix(['\'', '"']).unwrap_or(s);
    s.strip_suffix(['\'', '"']).unwrap_or(s)
}
