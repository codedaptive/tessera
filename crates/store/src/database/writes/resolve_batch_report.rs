//! `ResolveBatchReport`: what one `Store::persist_resolve_batch` did.

use crate::database::writes::batch_report::BatchReport;

/// The counts of one resolve batch, one per step it runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResolveBatchReport {
    /// What writing the batch's edges did, as `Store::write_batch` reports it.
    pub written: BatchReport,
    /// References removed by row id, as `Store::delete_references_by_row_id` counts them.
    pub deleted: usize,
    /// References marked failed, as `Store::park_references` counts them.
    pub parked: usize,
}
