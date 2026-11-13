//! `GoDecl`: one name a Go function body declares.

use super::GoDeclKind;

/// A declared name (fork `GoDecl`, `src/resolution/name-matcher.ts:3319-3341`). Offsets are bytes into the blanked
/// source. The fork's `callee` and `value` fields are left out: nothing in this crate reads them.
#[derive(Clone, Debug)]
pub(crate) struct GoDecl {
    /// Offset of the declared name.
    pub(crate) at: usize,
    pub(crate) kind: GoDeclKind,
    /// For a parameter: the offset of its function body's `{`.
    pub(crate) body: Option<usize>,
    /// The declared type as written, when the declaration writes one (`pkg.T`, `*Thing`).
    pub(crate) type_: Option<String>,
    /// The package a `:=` takes its value from: `clocktesting` in `c := clocktesting.NewFakeClock()`.
    pub(crate) from: Option<String>,
}
