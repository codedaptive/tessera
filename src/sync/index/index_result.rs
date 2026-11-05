//! `IndexResult`: what a cold build did.

use super::{IndexTimings, ResolutionOutcome, UnsupportedExtensionCount};
use crate::shared::ExtractionError;

/// The fork's `IndexResult`, for `index_repo`. The extraction counts add up to `files_discovered` when the build ran to the
/// end: `files_indexed + files_unsupported + files_skipped + files_errored`. The row counts are what the store's
/// writer reports it wrote, except for the synthesis count described below.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexResult {
    /// The build ran to the end and every write succeeded. A file's own error does not make it false.
    pub success: bool,
    /// The build was cancelled; what was written before stays written.
    pub cancelled: bool,
    /// Files discovery accepted.
    pub files_discovered: usize,
    /// Visible, nonexcluded files with a nonempty suffix that discovery rejected as unsupported, separate from
    /// the extraction counts. Absent for a zero tally, sync re-extraction, or cancellation already requested at
    /// the post-discovery metadata snapshot.
    pub files_skipped_unsupported: Option<usize>,
    /// At most five unsupported extensions, by descending count then shared locale order; present with the
    /// nonzero discovery total and absent whenever `files_skipped_unsupported` is absent.
    pub top_unsupported_extensions: Option<Vec<UnsupportedExtensionCount>>,
    /// Files extracted and stored, oversize ones (stored under their stamp) included.
    pub files_indexed: usize,
    /// Files stored without nodes because no extractor serves their language yet.
    pub files_unsupported: usize,
    /// Files not text to index (not stored), and empty extraction results outside file-level languages (stored).
    pub files_skipped: usize,
    /// Files whose extraction or read failed: deferred, failed and errored results are stored with their errors;
    /// unreadable ones are not stored.
    pub files_errored: usize,
    /// Nodes written.
    pub nodes_created: usize,
    /// Extraction and resolution edges written, plus synthesis's returned count on success. That count includes
    /// synthesized duplicates ignored by the store.
    pub edges_created: usize,
    /// Unresolved references written.
    pub references_stored: usize,
    /// Every file's errors and warnings, in sorted path order.
    pub errors: Vec<ExtractionError>,
    /// Whether resolution ran, and what it did.
    pub resolution: ResolutionOutcome,
    /// Where the time went.
    pub timings: IndexTimings,
    /// What went wrong outside the store without failing the build: a search sidecar call that failed.
    pub warnings: Vec<String>,
}
