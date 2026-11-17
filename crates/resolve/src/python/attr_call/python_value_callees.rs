//! The names a Python value calls as a whole expression.

use std::sync::LazyLock;

use ::regex::Regex;

use super::{python_conditional_arms, python_expr_shape};

// The fork's patterns (name-matcher.ts:28063-28064), JavaScript's ASCII `\w` as `[A-Za-z0-9_]`.
static AWAIT: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^await\s+").ok());
static CALL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^([A-Za-z_][A-Za-z0-9_.]*) ?\(\)$").ok());

/// The callees `value` calls as the whole expression or as a top-level conditional arm, in order (fork
/// `pythonValueCallees`, name-matcher.ts:28060-28066): `await make()` gives `make`, `A() if t else pkg.make()`
/// gives `A` and `pkg.make`, `Pool().acquire()` none. A local rebinding of one of them makes the value's evidence
/// wrong.
pub(crate) fn python_value_callees(value: &str) -> Vec<String> {
    let value = value.trim();
    if let Some((a, b)) = python_conditional_arms(value) {
        return [a, b].iter().flat_map(|arm| python_value_callees(arm)).collect();
    }
    let unawaited = AWAIT.as_ref().map_or(value.into(), |re| re.replace(value, ""));
    python_expr_shape(&unawaited)
        .and_then(|shape| Some(CALL.as_ref()?.captures(&shape)?.get(1)?.as_str().to_string()))
        .into_iter()
        .collect()
}
