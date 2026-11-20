//! `render_status_json`: the fork's `status --json` object of an initialized project.

use super::backend_label::backend_label;
use super::status_facts::StatusFacts;
use ::index::IndexState;
use ::serde_json::{json, Map, Value};
use ::shared::iso_utc;

/// The JSON line, keys in the fork's order and without a trailing newline. `nodesByKind` and `languages` hold only
/// the names with a count above zero, `filesByLanguage` every language read (as the fork's). The only fork keys left
/// out are `parsedFilesByLanguage` and `unparsedLanguages`: they need the fork's `yieldsSymbols` filter
/// (`src/extraction/grammars.ts:850`), which has no public port to call (tool-status's is private).
pub(crate) fn render_status_json(facts: &StatusFacts) -> String {
    let languages: Vec<&str> =
        facts.files_by_language.iter().filter(|(_, n)| *n > 0).map(|(name, _)| name.as_str()).collect();
    let frameworks = facts.frameworks_changed.as_ref().map(|c| json!({ "added": c.added, "removed": c.removed }));
    let mismatch = facts.mismatch.as_ref().map(|m| {
        json!({ "worktreeRoot": m.worktree_root.display().to_string(), "indexRoot": m.index_root.display().to_string() })
    });
    json!({
        "initialized": true,
        "version": facts.version,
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
            "builtWithVersion": facts.built_with_version,
            "builtWithExtractionVersion": facts.built_with_extraction_version,
            "currentExtractionVersion": facts.current_extraction_version,
            "reindexRecommended": facts.reindex_recommended,
            "frameworksChangedSinceIndex": frameworks,
            "state": facts.index_state.map(index_state_name),
            "pendingRefs": facts.pending_refs,
            "filesNeedingReindex": facts.health.needs_reindex.len(),
            "filesWithParseErrors": facts.health.parse_errors.len(),
        },
    })
    .to_string()
}

fn counts_object<'a>(rows: impl Iterator<Item = &'a (String, usize)>) -> Value {
    Value::Object(rows.map(|(name, n)| (name.clone(), Value::from(*n))).collect::<Map<_, _>>())
}

/// The fork's name for an index state (`src/index.ts`:2175-2189).
fn index_state_name(state: IndexState) -> &'static str {
    match state {
        IndexState::Indexing => "indexing",
        IndexState::Complete => "complete",
        IndexState::Partial => "partial",
        IndexState::Failed => "failed",
    }
}
