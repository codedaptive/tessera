//! `IndexProgress`: one progress report from a cold build.

use super::IndexPhase;

/// What `index_repo` hands its progress callback (the fork's `IndexProgress`). Reports come from the thread that
/// called `index_repo`, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexProgress {
    /// The step this report is about.
    pub phase: IndexPhase,
    /// How far the step is: files or references done so far.
    pub current: usize,
    /// How many the step has in all; 0 while scanning, when it is not known yet.
    pub total: usize,
    /// The accepted file just found during `Scanning`, or the file just finished during `Parsing`.
    pub current_file: Option<String>,
}
