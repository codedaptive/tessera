use super::test_lock_records::{identity, put, record};
use super::test_project::project;
use super::{read_writer_lock_at_path, WriterLockInfo};

#[test]
fn reads_the_record_at_the_given_path_judged_by_the_given_identity() {
    let (_tmp, root) = project("read-at-path", "p");
    let pid_path = root.join("named/writer.pid");
    let own = WriterLockInfo {
        root: Some(
            std::fs::canonicalize(&root)
                .unwrap()
                .to_str()
                .unwrap()
                .into(),
        ),
        ..record(std::process::id())
    };
    let copied = WriterLockInfo {
        root: Some("/elsewhere".into()),
        dir_id: Some("9:9".into()),
        db_id: Some("9:8".into()),
        ..record(std::process::id())
    };
    let reused = WriterLockInfo {
        pid_start: Some("another start".into()),
        ..record(std::process::id())
    };
    let cases = [
        ("own", Some(&own), identity("11:12", "11:13"), Some(&own)),
        ("copied", Some(&copied), identity("11:12", "11:13"), None),
        ("copied, no identity", Some(&copied), None, Some(&copied)),
        ("reused pid", Some(&reused), None, None),
        ("missing", None, None, None),
    ];
    for (case, on_disk, selected, expected) in cases {
        let _ = std::fs::remove_file(&pid_path);
        if let Some(info) = on_disk {
            put(&pid_path, info);
        }
        let got = read_writer_lock_at_path(&root, &pid_path, || selected);
        assert_eq!(got.as_ref(), expected, "{case}");
    }
    assert!(!root.join(".codegraph/writer.pid").exists());
}
