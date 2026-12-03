//! `OrphansOutput`: the report with the range it was read from, as the renderers take it.

use super::OrphansReport;
use tool_support::completeness::Completeness;

/// The fork's `OrphansOutput` (render.ts), with the report's completeness.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OrphansOutput {
    /// `<base>...HEAD`, or `<base>...HEAD plus uncommitted changes` (merge base to the working tree).
    pub basis: String,
    /// The full merge-base commit sha.
    pub merge_base: String,
    pub report: OrphansReport,
    /// Whether the report may be missing edges, and why (SPEC-codegraph-server rules 45-46).
    pub completeness: Completeness,
}
