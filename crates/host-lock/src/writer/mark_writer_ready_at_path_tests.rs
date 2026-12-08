use super::test_project::project;
use super::{mark_writer_ready_at_path, IndexIdentity, WriterLockInfo};
use std::path::Path;

fn record(pid: u32) -> WriterLockInfo {
    WriterLockInfo {
        pid,
        mode: "builder".into(),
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
fn marks_only_this_process_s_unready_record_at_the_given_path() {
    let (_tmp, root) = project("ready-at-path", "p");
    let pid_path = root.join("named/writer.pid");
    let own = WriterLockInfo {
        mode: "seed".into(),
        root: Some("/elsewhere".into()),
        ..record(std::process::id())
    };
    put(&pid_path, &own);
    mark_writer_ready_at_path(&pid_path, &root, || identity("11:12", "11:13")).unwrap();
    let on_disk: WriterLockInfo =
        serde_json::from_str(&std::fs::read_to_string(&pid_path).unwrap()).unwrap();
    assert_eq!(
        on_disk,
        WriterLockInfo {
            ready: Some(true),
            ..own
        }
    );

    let ready = WriterLockInfo {
        ready: Some(true),
        ..record(std::process::id())
    };
    let copied = WriterLockInfo {
        root: Some("/elsewhere".into()),
        dir_id: Some("9:9".into()),
        db_id: Some("9:8".into()),
        ..record(std::process::id())
    };
    for (case, unchanged) in [
        ("another pid", record(1)),
        ("already ready", ready),
        ("copied", copied),
    ] {
        put(&pid_path, &unchanged);
        let before = std::fs::read(&pid_path).unwrap();
        mark_writer_ready_at_path(&pid_path, &root, || identity("11:12", "11:13")).unwrap();
        assert_eq!(std::fs::read(&pid_path).unwrap(), before, "{case}");
    }
    assert!(!root.join(".codegraph/writer.pid").exists());
}
