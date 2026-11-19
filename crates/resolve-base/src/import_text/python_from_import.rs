//! `PythonFromImport`: one `from X import ...` statement found in Python text.

/// One `from <source> import <list>` statement.
pub(super) struct PythonFromImport {
    /// The module as written: relative dots then the dotted path (`..pkg.impl`, `.`).
    pub(super) source: String,
    /// Each plain name in the list as (name, alias); the alias is the name when there is no `as`.
    pub(super) names: Vec<(String, String)>,
    /// The list holds `*`.
    pub(super) star: bool,
}
