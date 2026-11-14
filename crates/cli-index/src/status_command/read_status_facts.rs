//! `read_status_facts`: an open project's statistics, as `status` prints them.

use super::status_facts::StatusFacts;
use ::extract_base::EXTRACTION_VERSION;
use ::host_lock::writer::is_rebuild_in_progress;
use ::repo_state::{PendingChangeCounts, WorktreeIndexMismatch};
use ::server_core::projects::ProjectHandle;
use ::store::location::code_graph_dir;
use ::store::{Store, StoreError, WAL_HEAL_THRESHOLD_BYTES};
use ::tool_support::project::{stat_index, IndexedProject};
use std::path::Path;

/// Reads the counts, kinds, languages, sizes, last index time and sidecar availability from `project`, the rebuild
/// lock of `project_path`, and the changes since the index from `count` over the project's root, store and `scan`
/// (production passes `repo_state::count_changes_since_index` and `watcher::project_scan_config`'s value: the
/// fork's unbounded `getChangedFiles`). A store or count error is the status's failure, as its Display text.
pub(crate) fn read_status_facts<S>(
    project: &IndexedProject,
    project_path: &Path,
    mismatch: Option<WorktreeIndexMismatch>,
    scan: &S,
    count: impl FnOnce(&Path, &Store, &S) -> Result<PendingChangeCounts, StoreError>,
) -> Result<StatusFacts, String> {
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
        Ok(StatusFacts {
            project_path: project_path.to_path_buf(),
            index_path: code_graph_dir(project_path),
            files: counts.files,
            nodes: counts.nodes,
            edges: counts.edges,
            pending_refs: counts.pending_references,
            db_bytes: stat_index(project.db_path()).db_bytes,
            wal_bytes: store.wal_size_bytes(),
            wal_heal_threshold: *WAL_HEAL_THRESHOLD_BYTES,
            last_indexed_ms: store.last_indexed_at()?,
            nodes_by_kind,
            files_by_language,
            changes: count(project.root(), store, scan)?,
            search_sidecar: matches!(project.search().as_deref(), Ok(Some(_))),
            rebuild_in_progress: is_rebuild_in_progress(project_path),
            mismatch,
            current_extraction_version: EXTRACTION_VERSION,
        })
    };
    read().map_err(|err| err.to_string())
}
