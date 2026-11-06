//! Classify the Kit's maintenance result without inferring success from a refused phase.

use persistence_kit::maintenance::{MaintenanceError, MaintenancePhase, MaintenanceReport};

use super::truncate_outcome::TruncateOutcome;

/// Only cancellation at the Vacuum boundary proves that TRUNCATE ran; it may still have been busy.
/// Every other result, including an unexpected `Ok`, is a refusal for the checkpoint-only caller.
pub(in crate::store::database) fn maintenance_outcome(
    result: &Result<MaintenanceReport, MaintenanceError>,
) -> TruncateOutcome {
    match result {
        Err(MaintenanceError::Cancelled {
            at_phase: MaintenancePhase::Vacuum,
        }) => TruncateOutcome::Checkpointed,
        _ => TruncateOutcome::Refused,
    }
}
