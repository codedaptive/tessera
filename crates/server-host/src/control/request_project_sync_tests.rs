use super::request_project_sync;
use super::request_project_sync::answer_of;
use crate::daemon::ServerPaths;
use ::builder::{BuildAnswer, SyncAnswer};
use ::shared::test_repo::TempDir;
use serde_json::json;
use std::path::Path;
use std::time::Duration;

const SYNC: &str = r#"{"success":true,"cancelled":false,"filesChecked":4,"added":["a.py"],"modified":["b.py"],
    "removed":[],"unchanged":2,"failed":[],"nodesRemoved":1,"edgesReattached":0,"referencesResurrected":0,
    "extraction":{"success":true,"cancelled":false,"filesDiscovered":2,"filesIndexed":2,"filesUnsupported":0,
    "filesSkipped":0,"filesErrored":0,"nodesCreated":7,"edgesCreated":3,"referencesStored":5,"errors":[],
    "resolutionError":null,"totalMs":12.5,"warnings":[]},"warnings":["owner warning"]}"#;

fn answer() -> SyncAnswer {
    SyncAnswer {
        success: true, cancelled: false, files_checked: 4, added: vec!["a.py".into()], modified: vec!["b.py".into()],
        removed: vec![], unchanged: 2, failed: vec![], nodes_removed: 1, edges_reattached: 0,
        references_resurrected: 0,
        extraction: BuildAnswer {
            success: true, cancelled: false, files_discovered: 2, files_indexed: 2, files_unsupported: 0,
            files_skipped: 0, files_errored: 0, nodes_created: 7, edges_created: 3, references_stored: 5,
            errors: vec![], resolution_error: None, total_ms: 12.5, warnings: vec![],
        },
        warnings: vec!["owner warning".into()],
    }
}

#[test]
fn a_reply_answers_the_routed_sync_or_none_for_the_in_process_path() {
    let sync: serde_json::Value = serde_json::from_str(SYNC).unwrap();
    let rows = [
        ("routed with sync", json!({"id": "sync", "result": {"routed": true, "result": {"filesChanged": 2, "sync": sync}}}), Some(Ok(answer()))),
        ("routed without sync", json!({"id": "sync", "result": {"routed": true, "result": {"filesChanged": 0}}}), None),
        ("not routed", json!({"id": "sync", "result": {"routed": false, "reason": "no builder"}}), None),
        ("error", json!({"id": "sync", "error": {"code": -32000, "message": "index locked", "data": {"errorName": "LockUnavailableError"}}}), Some(Err("index locked".to_string()))),
        ("malformed sync", json!({"id": "sync", "result": {"routed": true, "result": {"filesChanged": 1, "sync": {"success": true}}}}),
            Some(Err("the CodeGraph server's sync reply is not a sync answer".to_string()))),
    ];
    for (name, reply, expected) in rows {
        assert_eq!(answer_of(reply), expected, "{name}");
    }
}

mod integration {
    use super::*;

    #[test]
    fn zit_nonexistent_candidates_mean_no_server() {
        let temp = TempDir::new("sync-no-server");
        let paths = ServerPaths {
            state_dir: temp.path.clone(),
            state_id: "test".into(),
            pid_file: temp.path.join("server.pid"),
            log_file: temp.path.join("server.log"),
            http_port_file: temp.path.join("http-port"),
            sockets: vec![temp.path.join("missing-a.sock"), temp.path.join("missing-b.sock")],
        };
        assert_eq!(request_project_sync(&paths, Path::new("/r"), Duration::from_secs(1)), None);
    }
}
