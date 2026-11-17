//! What an assigned Python value says an attribute holds.

use std::sync::LazyLock;

use ::regex::Regex;

use super::{python_annotation_evidence, python_conditional_arms, python_expr_shape, PythonEvidence, PYTHON_RUNTIME_TYPES};

// The fork's patterns (name-matcher.ts:28012-28026), JavaScript's ASCII `\w` and `\d` as `[A-Za-z0-9_]`, `[0-9]`.
static AWAIT: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^await\s+").ok());
static LITERAL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:S(?: S)*|-?[0-9][A-Za-z0-9_.]*|True|False|\[\]|\{\}|\(\))$").ok());
static CALL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^([A-Za-z_][A-Za-z0-9_.]*) ?\(\)$").ok());
static NAME: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").ok());

/// What an assigned value says the attribute holds (fork `pythonValueEvidence`, name-matcher.ts:28005-28031). A
/// top-level conditional is `Arms` when both arms have evidence, else `None`. Otherwise a leading `await` is noted
/// and dropped, and the value's shape (`python_expr_shape`) decides: a literal or empty display is `Runtime`; a call
/// that is the whole value is `Runtime` for a runtime type, `Type` for a capitalised last segment (`Client(...)`,
/// `models.Client(...)`), else `Factory` (`make()`, `Client.from_env()`). An awaited literal, runtime type or class
/// is `None`. A bare name read in a `def` whose `signature` annotates that parameter is the annotation's evidence.
/// A call that is not the whole value (`Pool().acquire()`) is `None`.
pub(crate) fn python_value_evidence(raw: &str, signature: Option<&str>) -> Option<PythonEvidence> {
    let v = raw.trim();
    if let Some((a, b)) = python_conditional_arms(v) {
        let a = python_value_evidence(&a, signature);
        let b = python_value_evidence(&b, signature);
        return Some(PythonEvidence::Arms(Box::new(a?), Box::new(b?)));
    }
    let awaited = v.starts_with("await") && v[5..].starts_with(char::is_whitespace);
    let v = match AWAIT.as_ref() {
        Some(re) if awaited => re.replace(v, "").into_owned(),
        _ => v.to_string(),
    };
    let shape = python_expr_shape(&v)?;
    let is = |re: &LazyLock<Option<Regex>>| re.as_ref().is_some_and(|re| re.is_match(&shape));
    if is(&LITERAL) {
        return (!awaited).then_some(PythonEvidence::Runtime);
    }
    if let Some(callee) = CALL.as_ref().and_then(|re| re.captures(&shape)).and_then(|c| c.get(1)) {
        let callee = callee.as_str();
        if PYTHON_RUNTIME_TYPES.contains(&callee) {
            return (!awaited).then_some(PythonEvidence::Runtime);
        }
        if callee.rsplit('.').next().is_some_and(|last| last.starts_with(|c: char| c.is_ascii_uppercase())) {
            return (!awaited).then(|| PythonEvidence::Type { name: callee.to_string(), class_level: false });
        }
        return Some(PythonEvidence::Factory { callee: callee.to_string(), awaited });
    }
    let signature = signature.filter(|_| !awaited && NAME.as_ref().is_some_and(|re| re.is_match(&v)))?;
    let param = Regex::new(&format!(r"[(,]\s*\*{{0,2}}{}\s*:\s*([^,)=]+)", ::regex::escape(&v))).ok()?;
    python_annotation_evidence(param.captures(signature)?.get(1)?.as_str())
}
