//! The `RebuildLease` the lease's unit tests start from.

use std::collections::HashSet;

use super::{FenceKind, RebuildLease};

/// A fresh `Index` lease of `/project`: live, no writer, no jobs.
pub(super) fn lease() -> RebuildLease {
    RebuildLease {
        key: "/project".into(),
        root: "/project".into(),
        kind: FenceKind::Index,
        serial: 1,
        ending: false,
        released: false,
        holds_writer: false,
        jobs: HashSet::new(),
    }
}
