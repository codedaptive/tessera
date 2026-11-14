//! `render_status_json`: the fork's `status --json` object of an initialized project.

use super::backend_label::backend_label;
use super::status_facts::StatusFacts;
use ::serde_json::{json, Map, Value};
use ::shared::iso_utc;

/// The JSON line, keys in the fork's order and without a trailing newline. `nodesByKind` and `languages` hold only
/// the names with a count above zero, `filesByLanguage` every language read (as the fork's). The fork's facts this
/// command does not report (version, the build's versions, re-index advice, framework changes, the index state,
/// health and language coverage) are left out.
pub(crate) fn render_status_json(facts: &StatusFacts) -> String {
    let languages: Vec<&str> =
        facts.files_by_language.iter().filter(|(_, n)| *n > 0).map(|(name, _)| name.as_str()).collect();
    let mismatch = facts.mismatch.as_ref().map(|m| {
        json!({ "worktreeRoot": m.worktree_root.display().to_string(), "indexRoot": m.index_root.display().to_string() })
    });
    json!({
        "initialized": true,
        "projectPath": facts.project_path.display().to_string(),
        "indexPath": facts.index_path.display().to_string(),
        "lastIndexed": facts.last_indexed_ms.map(iso_utc),
        "fileCount": facts.files,
        "nodeCount": facts.nodes,
        "edgeCount": facts.edges,
        "dbSizeBytes": facts.db_bytes,
        "walSizeBytes": facts.wal_bytes,
        "backend": backend_label(facts.search_sidecar),
        "journalMode": "wal",
        "nodesByKind": counts_object(facts.nodes_by_kind.iter().filter(|(_, n)| *n > 0)),
        "languages": languages,
        "filesByLanguage": counts_object(facts.files_by_language.iter()),
        "pendingChanges": {
            "added": facts.changes.added,
            "modified": facts.changes.modified,
            "removed": facts.changes.removed,
        },
        "worktreeMismatch": mismatch,
        "rebuildInProgress": facts.rebuild_in_progress,
        "index": {
            "currentExtractionVersion": facts.current_extraction_version,
            "pendingRefs": facts.pending_refs,
        },
    })
    .to_string()
}

fn counts_object<'a>(rows: impl Iterator<Item = &'a (String, usize)>) -> Value {
    Value::Object(rows.map(|(name, n)| (name.clone(), Value::from(*n))).collect::<Map<_, _>>())
}
