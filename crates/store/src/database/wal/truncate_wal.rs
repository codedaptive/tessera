//! Run only PersistenceKit's TRUNCATE checkpoint, stopping maintenance before VACUUM (R-12, R-13).
//!
//! The checkpoint-only protocol is `shared::checkpoint_wal_only`, whose module comment cites the Kit lines.

use persistence_kit::SqliteStorage;

use super::maintenance_outcome::maintenance_outcome;
use super::truncate_outcome::TruncateOutcome;

/// Checkpoint without VACUUM. A disk-capacity refusal is a no-op the next open retries; the fork's
/// standalone checkpoint needs no such space. NotQuiescent cannot occur on the heal's own idle
/// connection, but is a no-op too. `Ok` is unreachable with the Kit's phase-boundary cancellation;
/// only cancellation at Vacuum proves the checkpoint ran, and its result may still have been busy.
pub(in crate::database) fn truncate_wal(storage: &SqliteStorage) -> TruncateOutcome {
    maintenance_outcome(&shared::checkpoint_wal_only(storage))
}
