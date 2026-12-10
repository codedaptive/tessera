//! `BuildAnswer`: a cold build's `IndexResult` as the builder's `init` and `index` replies carry it.

use serde::{Deserialize, Serialize};

use ::shared::ExtractionError;

/// What a build did, on the wire: `IndexResult`'s counts, errors and warnings field for field (but for
/// `files_skipped_unsupported`, which it does not carry), its resolution reduced to the error that stopped it
/// (`resolution_error`, set only for `ResolutionOutcome::Failed`) and its timings to `total_ms`. Built only by `From<&IndexResult>`, so the index types need no serde.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildAnswer {
    pub success: bool,
    pub cancelled: bool,
    pub files_discovered: usize,
    pub files_indexed: usize,
    pub files_unsupported: usize,
    pub files_skipped: usize,
    pub files_errored: usize,
    pub nodes_created: usize,
    pub edges_created: usize,
    pub references_stored: usize,
    pub errors: Vec<ExtractionError>,
    pub resolution_error: Option<String>,
    pub total_ms: f64,
    pub warnings: Vec<String>,
}
