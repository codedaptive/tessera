//! `RebuildLease`: one root's rebuild lease (4fdda779 fences.ts:52-89).

use super::FenceKind;

/// The lease a `fence` request took on `root` (`key` its canonical form). `serial` tells this lease from a later one
/// of the same root, so releasing one never touches the other. `released`: its locks are gone.
pub(crate) struct RebuildLease {
    pub(crate) key: String,
    pub(crate) root: String,
    pub(crate) kind: FenceKind,
    pub(crate) serial: u64,
    pub(crate) released: bool,
}
