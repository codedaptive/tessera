//! `RebuildFences::default`: no lease yet.

use std::collections::HashMap;

use super::RebuildFences;
use ::host_lock::writer::release_writer_lock;

impl Default for RebuildFences {
    /// No lease, the first serial 1, and locks released with `release_writer_lock`.
    fn default() -> Self {
        RebuildFences { leases: HashMap::new(), next_serial: 1, release: release_writer_lock }
    }
}
