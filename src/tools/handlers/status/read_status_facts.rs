//! `read_status_facts`: read what `codegraph_status` reports from one project.

use crate::store::StoreError;
use crate::sync::changes_since_index;
use crate::tools::project::{stat_index, IndexedProject};

use super::read_status_changes::read_status_changes;
use super::status_facts::StatusFacts;

/// The facts of `project` now: the store's counts (four `COUNT(*)`s and two grouped counts), the database file's
/// size, the latest indexing time, changes since the index, and whether a search sidecar answers. Kinds and
/// languages are listed by name, as the fork's `GROUP BY` lists them.
///
/// Errors from counts, grouped counts and the latest-time read propagate in the store's words. An unavailable or
/// failed changes measurement becomes unknown; sidecar errors mean unavailable, and stat failures use `stat_index`'s
/// fallback size.
pub fn read_status_facts(project: &IndexedProject) -> Result<StatusFacts, String> {
    let read = || -> Result<StatusFacts, StoreError> {
        let store = project.graph().store();
        let counts = store.counts()?;
        let mut nodes_by_kind: Vec<(String, usize)> = store
            .node_kind_counts()?
            .into_iter()
            .map(|(kind, n)| (kind.as_str().to_string(), n))
            .collect();
        nodes_by_kind.sort();
        let mut files_by_language: Vec<(String, usize)> = store
            .file_language_counts()?
            .into_iter()
            .map(|(language, n)| (language.as_str().to_string(), n))
            .collect();
        files_by_language.sort();
        // Project only the latest timestamp: status must not scan or decode whole file records for this value.
        let last_indexed_ms = store.last_indexed_at()?;
        Ok(StatusFacts {
            files: counts.files,
            nodes: counts.nodes,
            edges: counts.edges,
            db_bytes: stat_index(project.db_path()).db_bytes,
            last_indexed_ms,
            changes: read_status_changes(project, changes_since_index),
            search_sidecar: matches!(project.search().as_deref(), Ok(Some(_))),
            pending_references: counts.pending_references,
            nodes_by_kind,
            files_by_language,
        })
    };
    read().map_err(|err| err.to_string())
}
