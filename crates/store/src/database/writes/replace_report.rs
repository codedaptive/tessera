//! `ReplaceReport`: what one `Store::replace_file_rows` deleted and wrote.

use crate::store::database::writes::batch_report::BatchReport;

/// The counts of one replace: the nodes the old rows held, and what the new batch wrote.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReplaceReport {
    /// Nodes deleted with the replaced files' old rows (their edges, references and records go too, uncounted).
    pub deleted_nodes: usize,
    /// What the new batch wrote, as `Store::write_batch` reports it.
    pub written: BatchReport,
}
