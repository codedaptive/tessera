//! What other Python files write to a module global.

use std::collections::HashSet;

use super::PythonGlobalWrite;

/// What files other than a module global's own write to it (fork `pythonExternalWrites`' result,
/// name-matcher.ts:1266).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ExternalWrites {
    /// Production writes that add a type (the fork's `<module>.<name> = Cls(…)` through an import alias). Always
    /// empty here: with no Python import mappings the port cannot tell which module a production write lands on, so
    /// every production write sets `unknown` instead. Test files never add one in the fork either.
    pub(crate) writes: Vec<PythonGlobalWrite>,
    /// A production write leaves the global's type unknown.
    pub(crate) unknown: bool,
    /// The test files (`conftest.py` included) that write it: they install doubles, so a reference in one of them
    /// resolves nothing through the global.
    pub(crate) writers: HashSet<String>,
}
