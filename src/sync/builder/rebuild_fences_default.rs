//! Start an empty service-local lease registry (4fdda779 fences.ts:91-96).

use std::collections::HashMap;

use super::rebuild_fences::RebuildFences;
use crate::server::writer::release_writer_lock;

impl Default for RebuildFences {
    fn default() -> Self {
        Self { leases: HashMap::new(), next_serial: 1, release: release_writer_lock }
    }
}
