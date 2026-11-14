//! `OrphansOutput`: the report with the range it was read from, as the renderers take it.

use super::OrphansReport;

/// The fork's `OrphansOutput` (render.ts).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OrphansOutput {
    /// `<base>...HEAD`, or `<base>...HEAD plus uncommitted changes` (merge base to the working tree).
    pub basis: String,
    /// The full merge-base commit sha.
    pub merge_base: String,
    pub report: OrphansReport,
}
