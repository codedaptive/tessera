//! `RebuildLease`: one root's rebuild lease (4fdda779 fences.ts:52-89).

use std::collections::HashSet;

use super::FenceKind;

/// The lease a `fence` request took on `root` (`key` its canonical form). `serial` tells this lease from a later one
/// of the same root, so ending one never touches the other. `ending`: `unfence` was asked for, or the builder is
/// stopping, so a lease job that has not started refuses to run. `released`: its locks are gone. `holds_writer`: a
/// lease job took `writer.pid`, released with the lease. `jobs`: the ids of the lease's queued and running jobs.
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
