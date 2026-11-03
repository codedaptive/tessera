//! `read_status_facts`: read what `codegraph_status` reports from one project.

use crate::store::StoreError;
use crate::tools::project::{stat_index, IndexedProject};

use super::status_facts::StatusFacts;

/// The facts of `project` now: the store's counts (four `COUNT(*)`s and two grouped counts), the database file's
/// size, the latest indexing time, and whether a search sidecar answers. Kinds and languages are listed by name,
/// as the fork's `GROUP BY` lists them. The changes since the index are not measured here (`changes` is `None`).
///
/// TODO(store-read: last_indexed_at): the latest time is the largest `indexed_at` of every file record, read whole
/// (`Store::all_files`); the fork reads it in one aggregate (`SELECT MAX(indexed_at) AS last FROM files`), asked of
/// the store lane.
///
/// An error is a store read that failed, in the store's words.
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
        let last_indexed_ms = store.all_files()?.iter().map(|f| f.indexed_at).max();
        Ok(StatusFacts {
            files: counts.files,
            nodes: counts.nodes,
            edges: counts.edges,
            db_bytes: stat_index(project.db_path()).db_bytes,
            last_indexed_ms,
            changes: None,
            search_sidecar: matches!(project.search().as_deref(), Ok(Some(_))),
            pending_references: counts.pending_references,
            nodes_by_kind,
            files_by_language,
        })
    };
    read().map_err(|err| err.to_string())
}
