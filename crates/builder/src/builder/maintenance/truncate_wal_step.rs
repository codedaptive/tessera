//! `truncate_wal_step`: one held root's TRUNCATE WAL checkpoint, through the store's public operation.

use std::path::Path;

use super::super::root_key::root_key;
use super::super::service_shared::ServiceShared;
use super::step_outcome_of::step_outcome_of;
use super::StepOutcome;

/// Runs `Store::truncate_wal` on the root's store when the root is held, not released, and owned by this process,
/// after releasing the service lock. Any other root is a `Failed` step naming it. Store's public API only (R-13: never
/// PersistenceKit directly).
pub(super) fn truncate_wal_step(shared: &ServiceShared, root: &str) -> StepOutcome {
    let store = {
        let state = shared.lock();
        state
            .holds
            .get(&root_key(Path::new(root)))
            .filter(|hold| !hold.closed && hold.owner)
            .and_then(|hold| hold.store.clone())
    };
    match store {
        Some(store) => step_outcome_of(store.truncate_wal()),
        None => StepOutcome::Failed(format!("{root} is not held for writing by the index builder")),
    }
}
