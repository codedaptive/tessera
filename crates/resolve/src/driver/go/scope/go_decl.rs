//! `GoDecl`: one name a Go function body declares.

use super::{GoDeclKind, GoDeclValue};

/// A declared name (fork `GoDecl`, `src/resolution/name-matcher.ts:3319-3340`). Offsets are bytes into the blanked
/// source.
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
    /// The function of the file's own package a `:=` takes its value from: `newStore` in `s := newStore(x)`.
    pub(crate) callee: Option<String>,
    /// Where a `:=`'s values, or those of a `var` that writes no type, start, and this name's place among them.
    pub(crate) value: Option<GoDeclValue>,
}
