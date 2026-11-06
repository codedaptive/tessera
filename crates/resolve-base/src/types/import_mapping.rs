//! `ImportMapping`: one name a file imports.

/// An import binding of a file (the fork's `ImportMapping`).
#[derive(Debug, Clone, PartialEq)]
pub struct ImportMapping {
    /// Local name used in the file.
    pub local_name: String,
    /// Original exported name (differs when aliased).
    pub exported_name: String,
    /// Source module or path.
    pub source: String,
    /// Whether it is a default import.
    pub is_default: bool,
    /// Whether it is a namespace import (`import * as X`).
    pub is_namespace: bool,
    /// The project file the source resolves to, when local.
    pub resolved_path: Option<String>,
}
