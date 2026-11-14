use super::render_status_json::render_status_json;
use super::render_status_text_tests::facts;
use repo_state::{PendingChangeCounts, WorktreeIndexMismatch};

#[test]
fn ordered_json_has_null_mismatch_and_filters_zero_kind_and_language_names() {
    let mut f = facts();
    f.nodes_by_kind = vec![("function".into(), 3), ("zero".into(), 0)];
    f.files_by_language = vec![("rust".into(), 2), ("zero".into(), 0)];
    assert_eq!(render_status_json(&f), concat!(
        "{\"initialized\":true,\"projectPath\":\"/repo\",\"indexPath\":\"/repo/.codegraph\",",
        "\"lastIndexed\":null,\"fileCount\":2,\"nodeCount\":3,\"edgeCount\":4,",
        "\"dbSizeBytes\":1048576,\"walSizeBytes\":0,",
        "\"backend\":\"PersistenceKit (SQLite) — full WAL + search sidecar\",\"journalMode\":\"wal\",",
        "\"nodesByKind\":{\"function\":3},\"languages\":[\"rust\"],",
        "\"filesByLanguage\":{\"rust\":2,\"zero\":0},",
        "\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0},",
        "\"worktreeMismatch\":null,\"rebuildInProgress\":false,",
        "\"index\":{\"currentExtractionVersion\":28,\"pendingRefs\":0}}"
    ));
}

#[test]
fn ordered_json_has_mismatch_object_timestamp_and_no_sidecar_label() {
    let mut f = facts();
    f.mismatch = Some(WorktreeIndexMismatch { worktree_root: "/work".into(), index_root: "/repo".into() });
    f.last_indexed_ms = Some(0);
    f.search_sidecar = false;
    f.rebuild_in_progress = true;
    f.pending_refs = 7;
    f.changes = PendingChangeCounts { added: 1, modified: 2, removed: 3 };
    assert_eq!(render_status_json(&f), concat!(
        "{\"initialized\":true,\"projectPath\":\"/repo\",\"indexPath\":\"/repo/.codegraph\",",
        "\"lastIndexed\":\"1970-01-01T00:00:00.000Z\",\"fileCount\":2,\"nodeCount\":3,\"edgeCount\":4,",
        "\"dbSizeBytes\":1048576,\"walSizeBytes\":0,",
        "\"backend\":\"PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)\",\"journalMode\":\"wal\",",
        "\"nodesByKind\":{\"function\":3},\"languages\":[\"rust\"],\"filesByLanguage\":{\"rust\":2},",
        "\"pendingChanges\":{\"added\":1,\"modified\":2,\"removed\":3},",
        "\"worktreeMismatch\":{\"worktreeRoot\":\"/work\",\"indexRoot\":\"/repo\"},",
        "\"rebuildInProgress\":true,\"index\":{\"currentExtractionVersion\":28,\"pendingRefs\":7}}"
    ));
}
