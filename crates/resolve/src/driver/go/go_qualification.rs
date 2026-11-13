//! `GoQualification`: the package a Go reference is written through.

use super::GoImport;

/// What `go_ref_qualification` reads (fork `GoQualification`, `src/resolution/name-matcher.ts:3096-3146`). All
/// `None` for a name written bare.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct GoQualification {
    /// The qualifier written before the name: `http` in `http.Handler`.
    pub(crate) written: Option<String>,
    /// The file's import that binds `written`.
    pub(crate) imported: Option<GoImport>,
    /// For a call through a local that shadows an import: the import of the package its type is from.
    pub(crate) type_package: Option<GoImport>,
}
