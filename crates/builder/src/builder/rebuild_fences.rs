//! `RebuildFences`: one service's rebuild leases (4fdda779 fences.ts:1-31, 91-96).

use std::collections::HashMap;
use std::path::Path;

use super::RebuildLease;

/// The leases this service holds, by canonical root, behind the service's one lock with its queue: one registry
/// per service, so the roots one service fences are not another's. While a root is fenced the builder keeps its
/// `rebuild.pid`, which keeps every other process off the index; inside this process that record names this pid,
/// so the builder's own holders and seeders ask `rebuild_held`, which adds this registry.
pub(crate) struct RebuildFences {
    pub(super) leases: HashMap<String, RebuildLease>,
    /// The serial the next lease gets.
    pub(super) next_serial: u64,
    /// Releases one lock file of a root: `release_writer_lock`, which tests replace to see the order of releases.
    pub(super) release: fn(&Path, &str),
}
