//! One root's rebuild lease (4fdda779 fences.ts:52-89).

use std::collections::HashSet;

use super::FenceKind;

/// Identity and locks stay with one lease even when a later lease takes the same root.
pub(crate) struct RebuildLease {
    pub(crate) key: String,
    pub(crate) root: String,
    pub(crate) kind: FenceKind,
    pub(crate) serial: u64,
    pub(crate) ending: bool,
    pub(crate) released: bool,
    pub(super) holds_writer: bool,
    pub(super) jobs: HashSet<String>,
}
