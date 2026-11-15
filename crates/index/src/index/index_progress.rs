//! `IndexProgress`: one progress report from a cold build.

use super::IndexPhase;

/// What `index_repo` hands its progress callback (the fork's `IndexProgress`). Reports come from the thread that
/// called `index_repo`, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexProgress {
    /// The step this report is about.
    pub phase: IndexPhase,
    /// How far the step is: files, references or synthesis steps done so far. During `Parsing`, the files handed
    /// over so far, which a report on a file that arrived out of order or a file past its budget repeats.
    pub current: usize,
    /// How many files, references or synthesis steps the step has in all; 0 while scanning, when it is not known
    /// yet.
    pub total: usize,
    /// The accepted file just found during `Scanning`; during `Parsing`, the file just handed over, or a file that
    /// arrived out of order, or the file past its budget.
    pub current_file: Option<String>,
}
