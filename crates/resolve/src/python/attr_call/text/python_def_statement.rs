//! One statement-level line of a Python `def` body.

/// One statement-level line of a `def` body (fork `pythonDefStatements`' body entry, name-matcher.ts:28132): its
/// 1-based line number, its statements (strings blanked, split on `;`), and the name of the nested `def` or `class`
/// whose header the line is (its statements then empty).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PythonDefStatement {
    pub(crate) line: usize,
    pub(crate) statements: Vec<String>,
    pub(crate) nested: Option<String>,
}
