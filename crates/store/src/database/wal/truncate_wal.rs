//! Run only PersistenceKit's TRUNCATE checkpoint, stopping maintenance before VACUUM (R-12, R-13).
//!
//! Kit `sqlite.rs:1603-1615` checks cancellation before each phase's progress callback. The callback
//! marks WalCheckpoint; cancellation then stops at Vacuum (`sqlite.rs:1664-1677`), after TRUNCATE.

use std::sync::atomic::{AtomicBool, Ordering};

use persistence_kit::maintenance::{MaintenancePhase, MaintenanceProgress};
use persistence_kit::{SqliteStorage, Storage};

use super::maintenance_outcome::maintenance_outcome;
use super::truncate_outcome::TruncateOutcome;

/// Checkpoint without VACUUM. A disk-capacity refusal is a no-op the next open retries; the fork's
/// standalone checkpoint needs no such space. NotQuiescent cannot occur on the heal's own idle
/// connection, but is a no-op too. `Ok` is unreachable with the Kit's phase-boundary cancellation;
/// only cancellation at Vacuum proves the checkpoint ran, and its result may still have been busy.
pub(in crate::store::database) fn truncate_wal(storage: &SqliteStorage) -> TruncateOutcome {
    let checkpoint_started = AtomicBool::new(false);
    maintenance_outcome(&storage.perform_maintenance(
        Some(&|progress: MaintenanceProgress| {
            if progress.phase == MaintenancePhase::WalCheckpoint {
                checkpoint_started.store(true, Ordering::Relaxed);
            }
        }),
        Some(&|| checkpoint_started.load(Ordering::Relaxed)),
    ))
}
