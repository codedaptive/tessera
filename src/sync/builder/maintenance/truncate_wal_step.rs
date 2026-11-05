//! `truncate_wal_step`: the seam for the store's public WAL checkpoint operation.

use super::StepOutcome;

/// No checkpoint is attempted until the store exposes its public truncate operation.
pub(super) fn truncate_wal_step(_root: &str) -> StepOutcome {
    StepOutcome::NotAvailable(
        "store's public Store::truncate_wal has not landed (Coord-store #5370); R-13: never PersistenceKit directly"
            .into(),
    )
}
