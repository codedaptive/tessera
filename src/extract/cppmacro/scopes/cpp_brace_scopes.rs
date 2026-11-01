//! `CppBraceScopes`: what the fork's `scanCppBraceScopes` returns.

use std::collections::HashMap;

use super::NestedIntervals;

/// The braces and namespaces of a C++ text, as `scan_cpp_brace_scopes` read them (`CppBraceScopes::new` builds
/// one). Offsets are UTF-16 offsets.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CppBraceScopes {
    /// Each `{` offset's first `}`.
    pub(crate) closes: HashMap<usize, usize>,
    /// The named namespaces' braces, each with its name as written.
    pub(crate) namespaces: NestedIntervals<String>,
    /// Every brace pair that nests, each with whether it opens a namespace.
    pub(crate) scopes: NestedIntervals<bool>,
    /// The offset each line starts at.
    pub(crate) line_starts: Vec<usize>,
}
