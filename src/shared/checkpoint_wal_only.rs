//! `checkpoint_wal_only`: PersistenceKit's maintenance pass stopped after its WAL checkpoint, before VACUUM (R-12,
//! R-13). One adapter for every caller that wants the TRUNCATE checkpoint alone (store's WAL heal, tools' search base
//! build; Kong K-39). Each caller keeps its own reading of the result.
//!
//! Kit `sqlite.rs:1603-1615` checks cancellation before each phase's progress callback. The callback marks
//! WalCheckpoint; cancellation then stops at Vacuum (`sqlite.rs:1664-1677`), after TRUNCATE.

use std::sync::atomic::{AtomicBool, Ordering};

use persistence_kit::maintenance::{
    MaintenanceError, MaintenancePhase, MaintenanceProgress, MaintenanceReport,
};
use persistence_kit::Storage;

/// Runs the Kit's maintenance on `storage` and cancels it at the first phase boundary after WalCheckpoint, so VACUUM
/// never runs. Returns the Kit's raw result: `Err(Cancelled { at_phase: Vacuum })` is the only answer that proves the
/// checkpoint ran (busy or not); a refusal before it (an open transaction, disk capacity) comes back as the Kit gave it.
pub fn checkpoint_wal_only(
    storage: &dyn Storage,
) -> Result<MaintenanceReport, MaintenanceError> {
    let checkpoint_started = AtomicBool::new(false);
    storage.perform_maintenance(
        Some(&|progress: MaintenanceProgress| {
            if progress.phase == MaintenancePhase::WalCheckpoint {
                checkpoint_started.store(true, Ordering::Relaxed);
            }
        }),
        Some(&|| checkpoint_started.load(Ordering::Relaxed)),
    )
}
