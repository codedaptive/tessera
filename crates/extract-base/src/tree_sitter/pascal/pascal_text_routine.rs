//! A routine header read from the Pascal source text, for a broken tree's regions (tree-sitter.ts:782-788).

use std::collections::HashMap;

/// The header's line, the class it belongs to, the routine's lowercased name and the names it declares, as
/// `PascalScope` holds them for a parsed routine.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PascalTextRoutine {
    pub(crate) line: u32,
    pub(crate) class_qn: Option<String>,
    pub(crate) routine: Option<String>,
    pub(crate) locals: HashMap<String, Option<String>>,
}
