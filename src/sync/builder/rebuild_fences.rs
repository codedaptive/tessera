//! One service's rebuild leases (4fdda779 fences.ts:91-96).

use std::collections::HashMap;
use std::path::Path;

use super::RebuildLease;

/// Protected by the service's one lock, together with its queue.
pub(crate) struct RebuildFences {
    pub(super) leases: HashMap<String, RebuildLease>,
    pub(super) next_serial: u64,
    /// Best-effort release; tests replace it to observe lock release order.
    pub(super) release: fn(&Path, &str),
}
