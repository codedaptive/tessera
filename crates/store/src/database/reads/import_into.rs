//! `ImportInto`: the importing file, language and written module specifier of one import edge.

use crate::shared::Language;

/// One importing edge's source context. Several edges may give identical values; `imports_into` keeps them all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportInto {
    /// The source node's file.
    pub file_path: String,
    /// The source node's language.
    pub language: Language,
    /// The SQL TEXT result of extracting `metadata.refName`: strings are decoded, arrays/objects kept as JSON
    /// text, and absent, null, malformed or numeric/boolean values give `None`, as in the fork's SQL-result check.
    pub ref_name: Option<String>,
}
