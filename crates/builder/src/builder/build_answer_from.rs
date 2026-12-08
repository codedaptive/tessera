//! `BuildAnswer: From<&IndexResult>`: the one place a build's result maps to the wire.

use super::BuildAnswer;
use ::index::IndexResult;
use ::index::ResolutionOutcome;

impl From<&IndexResult> for BuildAnswer {
    /// Copies the counts, errors and warnings as they are; `resolution_error` is the error of a resolution a store
    /// error stopped and none when it ran or did not run; `total_ms` is the whole build's time.
    fn from(result: &IndexResult) -> BuildAnswer {
        BuildAnswer {
            success: result.success,
            cancelled: result.cancelled,
            files_discovered: result.files_discovered,
            files_indexed: result.files_indexed,
            files_unsupported: result.files_unsupported,
            files_skipped: result.files_skipped,
            files_errored: result.files_errored,
            nodes_created: result.nodes_created,
            edges_created: result.edges_created,
            references_stored: result.references_stored,
            errors: result.errors.clone(),
            resolution_error: match &result.resolution {
                ResolutionOutcome::Failed { error } => Some(error.clone()),
                ResolutionOutcome::Ran(_) | ResolutionOutcome::NotRun { .. } => None,
            },
            total_ms: result.timings.total_ms,
            warnings: result.warnings.clone(),
        }
    }
}
