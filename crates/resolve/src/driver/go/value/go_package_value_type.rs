//! `GoPackageValueType`: the type a Go package-level variable or constant's declaration writes.

/// A Go package-level value's type as its declaration writes it, with the declaring file (fork `GoPackageValueType`,
/// `src/resolution/name-matcher.ts:26308-26309`, less its null, which is `Some(None)` here).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GoPackageValueType {
    pub(crate) written: String,
    pub(crate) file: String,
}
