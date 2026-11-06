//! `ResolutionResult`: what a resolution run returns.

use super::{ResolutionStats, ResolvedRef, UnresolvedRef};

/// The outcome of resolving a batch of references.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResolutionResult {
    /// References linked to a target.
    pub resolved: Vec<ResolvedRef>,
    /// References that could not be resolved.
    pub unresolved: Vec<UnresolvedRef>,
    /// The counts.
    pub stats: ResolutionStats,
}
