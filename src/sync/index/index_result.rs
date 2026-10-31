//! `IndexResult`: what a cold build did.

use super::{IndexTimings, ResolutionOutcome};
use crate::shared::ExtractionError;

/// The fork's `IndexResult`, for `index_repo`. The file counts add up to `files_discovered` when the build ran to the
/// end: `files_indexed + files_unsupported + files_skipped + files_errored`. The row counts are what the store's
/// writer reports it wrote.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexResult {
    /// The build ran to the end and every write succeeded. A file's own error does not make it false.
    pub success: bool,
    /// The build was cancelled; what was written before stays written.
    pub cancelled: bool,
    /// Files discovery found.
    pub files_discovered: usize,
    /// Files extracted and stored, oversize ones (stored under their stamp) included.
    pub files_indexed: usize,
    /// Files stored without nodes because no extractor serves their language yet.
    pub files_unsupported: usize,
    /// Files not stored: not text to index.
    pub files_skipped: usize,
    /// Files whose extraction or read failed: deferred and failed ones are stored with their error, unreadable
    /// ones are not stored.
    pub files_errored: usize,
    /// Nodes written.
    pub nodes_created: usize,
    /// Edges written, extraction's and resolution's.
    pub edges_created: usize,
    /// Unresolved references written.
    pub references_stored: usize,
    /// Every file's errors and warnings, in discovery order.
    pub errors: Vec<ExtractionError>,
    /// Whether resolution ran, and what it did.
    pub resolution: ResolutionOutcome,
    /// Where the time went.
    pub timings: IndexTimings,
    /// What went wrong outside the store without failing the build: a search sidecar call that failed.
    pub warnings: Vec<String>,
}
