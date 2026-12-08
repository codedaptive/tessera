use super::test_project::project;
use super::{is_rebuild_in_progress_at_path, IndexIdentity, WriterLockInfo};
use ::shared::test_pids::dead_pid;
use std::path::Path;

fn record(pid: u32) -> WriterLockInfo {
    WriterLockInfo {
        pid,
        mode: "rebuild".into(),
        started_at: 1,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: None,
    }
}

fn put(pid_path: &Path, info: &WriterLockInfo) {
    std::fs::create_dir_all(pid_path.parent().unwrap()).unwrap();
    std::fs::write(pid_path, serde_json::to_string(info).unwrap()).unwrap();
}

fn identity(dir: &str, db: &str) -> Option<IndexIdentity> {
    Some(IndexIdentity {
        dir_id: dir.into(),
        db_id: db.into(),
        db_links: 1,
    })
}

#[test]
fn only_another_live_holder_at_the_given_path_is_a_rebuild() {
    let (_tmp, root) = project("rebuild-at-path", "p");
    let pid_path = root.join("named/rebuild.pid");
    let copied = WriterLockInfo {
        root: Some("/elsewhere".into()),
        dir_id: Some("9:9".into()),
        db_id: Some("9:8".into()),
        ..record(1)
    };
    let cases = [
        ("another live pid", Some(record(1)), true),
        ("own pid", Some(record(std::process::id())), false),
        ("dead pid", Some(record(dead_pid())), false),
        ("copied", Some(copied), false),
        ("missing", None, false),
    ];
    for (case, on_disk, expected) in cases {
        let _ = std::fs::remove_file(&pid_path);
        if let Some(info) = &on_disk {
            put(&pid_path, info);
        }
        let got = is_rebuild_in_progress_at_path(&pid_path, &root, || identity("11:12", "11:13"));
        assert_eq!(got, expected, "{case}");
    }
    assert!(!root.join(".codegraph/rebuild.pid").exists());
}
