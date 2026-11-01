//! `StatusFacts`: what `codegraph_status` reports.

use super::change_counts::ChangeCounts;

/// Everything the status text prints, read from one project (`read_status_facts`) so the rendering
/// (`render_status`) is a pure function of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatusFacts {
    /// File records.
    pub files: usize,
    /// Nodes.
    pub nodes: usize,
    /// Edges.
    pub edges: usize,
    /// The database file's size in bytes.
    pub db_bytes: u64,
    /// The latest `indexed_at` of any file, in milliseconds since the epoch; `None` when no file is indexed.
    pub last_indexed_ms: Option<i64>,
    /// The working tree's changes since the index; `None` when they were not measured.
    pub changes: Option<ChangeCounts>,
    /// Whether the project has a search sidecar to search with.
    pub search_sidecar: bool,
    /// References still pending resolution (an interrupted index run left them).
    pub pending_references: usize,
    /// Nodes per kind, the kinds that have any, by kind name.
    pub nodes_by_kind: Vec<(String, usize)>,
    /// Files per language, the languages that have any, by language name.
    pub files_by_language: Vec<(String, usize)>,
}
