//! The top-level shape of a complete Python expression.

use super::python_expr_scan;

/// The shape `python_expr_scan` reads, without why it has none (fork `pythonExprShape`,
/// name-matcher.ts:27965-27967).
pub(crate) fn python_expr_shape(raw: &str) -> Option<String> {
    python_expr_scan(raw).0
}
