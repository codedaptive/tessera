//! `ResolutionOutcome`: whether a cold build resolved its references, and what came of it.

/// The resolution step's result in an `IndexResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolutionOutcome {
    /// Resolution did not run; the references stay pending in the store for a later run.
    NotRun {
        /// Why: no resolution context was given, or the build was cancelled first.
        reason: String,
    },
    /// Resolution ran over every pending reference.
    Ran {
        /// References tried.
        references: usize,
        /// References linked to a target.
        resolved: usize,
        /// References that found no target, parked as failed.
        unresolved: usize,
        /// Edges written for the resolved references (a reference with several targets gives several).
        edges: usize,
    },
}
