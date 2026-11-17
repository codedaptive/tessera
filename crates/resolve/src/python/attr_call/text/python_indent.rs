//! The indent of a Python line.

/// The length of `line`'s leading whitespace (the fork's `l.length - l.trimStart().length`, name-matcher.ts:28140
/// and :28274).
pub(crate) fn python_indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}
