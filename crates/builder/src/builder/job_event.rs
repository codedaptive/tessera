//! `JobEvent`: one job's start or end, for `builder.log`.

use crate::sync::JobKind;

/// The fork's `JobEvent`: a job started, or ended (`error`: why it failed, `None` when it succeeded).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobEvent {
    Start { kind: JobKind, root: String },
    End { kind: JobKind, root: String, error: Option<String> },
}
