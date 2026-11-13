//! One routine or anonymous method the Pascal walk is inside (tree-sitter.ts:906-912).

use std::collections::HashMap;

/// The names a routine or anonymous method declares, lowercased, each with the class or record type it is declared
/// with (`None`: none a name can stand for), the class the routine belongs to, and the routine's own name.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PascalScope {
    pub(crate) locals: HashMap<String, Option<String>>,
    pub(crate) class_qn: Option<String>,
    pub(crate) routine: Option<String>,
    /// The line of the routine's header (0: none), for a broken tree's regions.
    pub(crate) start_line: u32,
}
