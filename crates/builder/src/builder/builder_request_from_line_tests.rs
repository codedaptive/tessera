use super::BuilderRequest;
use crate::registry::ProjectKind;

#[test]
fn each_op_reads_by_the_forks_names() {
    let read = |line: &str| BuilderRequest::from_line(line).unwrap();
    assert_eq!(
        read(r#"{"id":1,"op":"ensure","projectPath":"/p/src","anchorRoot":"/p"}"#),
        BuilderRequest::Ensure { id: 1, project_path: "/p/src".into(), anchor_root: Some("/p".into()) }
    );
    assert_eq!(read(r#"{"id":2,"op":"caughtUp","root":"/p"}"#), BuilderRequest::CaughtUp { id: 2, root: "/p".into() });
    assert_eq!(read(r#"{"id":3,"op":"sync","root":"/p"}"#), BuilderRequest::Sync { id: 3, root: "/p".into() });
    assert_eq!(read("{\"id\":4,\"op\":\"release\",\"root\":\"/p\"}\n"), BuilderRequest::Release { id: 4, root: "/p".into() });
    assert_eq!(
        read(r#"{"id":5,"op":"seedWorktree","projectPath":"/p/w"}"#),
        BuilderRequest::SeedWorktree { id: 5, project_path: "/p/w".into() }
    );
    assert_eq!(
        read(r#"{"id":3,"op":"syncPaths","root":"/r","paths":["src/a.rs"]}"#),
        BuilderRequest::SyncPaths { id: 3, root: "/r".into(), paths: vec!["src/a.rs".into()] }
    );
    assert_eq!(
        read(r#"{"id":8,"op":"register","root":"/r","base":"/b","kind":"overlay"}"#),
        BuilderRequest::Register { id: 8, root: "/r".into(), base: "/b".into(), kind: ProjectKind::Overlay }
    );
}

#[test]
fn an_anchor_that_is_not_a_string_is_no_anchor() {
    for anchor in ["5", "null", "{\"x\":1}"] {
        let line = format!(r#"{{"id":1,"op":"ensure","projectPath":"/p","anchorRoot":{anchor}}}"#);
        assert_eq!(
            BuilderRequest::from_line(&line).unwrap(),
            BuilderRequest::Ensure { id: 1, project_path: "/p".into(), anchor_root: None },
            "{anchor}"
        );
    }
    let without = BuilderRequest::Ensure { id: 1, project_path: "/p".into(), anchor_root: None };
    assert_eq!(serde_json::to_string(&without).unwrap(), r#"{"op":"ensure","id":1,"projectPath":"/p"}"#);
}

#[test]
fn an_unknown_op_or_a_missing_field_is_an_error() {
    assert!(BuilderRequest::from_line(r#"{"id":1,"op":"fresh","root":"/p"}"#).is_err());
    assert!(BuilderRequest::from_line(r#"{"id":1,"op":"sync"}"#).is_err());
    assert!(BuilderRequest::from_line("not json").is_err());
}

#[test]
fn clean_up_queue_reads_and_writes_as_clean_up_queue_with_its_id() {
    let request = BuilderRequest::CleanUpQueue { id: 7 };
    assert_eq!(BuilderRequest::from_line(r#"{"id":7,"op":"cleanUpQueue"}"#).unwrap(), request);
    let written: serde_json::Value = serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
    assert_eq!(written, serde_json::json!({ "id": 7, "op": "cleanUpQueue" }));
}

#[test]
fn run_maintenance_reads_and_writes_as_run_maintenance_with_its_id() {
    let request = BuilderRequest::RunMaintenance { id: 12 };
    assert_eq!(BuilderRequest::from_line(r#"{"id":12,"op":"runMaintenance"}"#).unwrap(), request);
    let written: serde_json::Value = serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
    assert_eq!(written, serde_json::json!({ "id": 12, "op": "runMaintenance" }));
}
