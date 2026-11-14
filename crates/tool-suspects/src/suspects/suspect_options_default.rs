//! `SuspectOptions::default`: the fork's defaults.

use super::SuspectOptions;

/// The fork's `DEFAULT_MAX_EDGES_PER_TARGET`.
const DEFAULT_MAX_EDGES_PER_TARGET: usize = 5;

impl Default for SuspectOptions {
    /// No target limit and five edges per target.
    fn default() -> Self {
        SuspectOptions { limit: None, max_edges_per_target: DEFAULT_MAX_EDGES_PER_TARGET }
    }
}
