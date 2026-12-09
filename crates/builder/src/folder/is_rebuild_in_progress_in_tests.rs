//! A named-folder rebuild is in progress only for another live process with a current lock record.

use repo_state::git::temp_dir;
use shared::test_pids::dead_pid;

use super::is_rebuild_in_progress_in;

#[test]
fn is_rebuild_in_progress_in_is_another_live_holder_of_the_named_folder() {
    let rows = [
        ("this process", Some(std::process::id()), "", false),
        ("a dead process", Some(dead_pid()), "", false),
        ("another live process", Some(std::os::unix::process::parent_id()), "", true),
        ("reused pid", Some(std::os::unix::process::parent_id()), r#", "pidStart":"another start""#, false),
        ("no record", None, "", false),
    ];
    let mut failed = Vec::new();
    for (name, pid, stamp, expected) in rows {
        let root = temp_dir("rebuild-in");
        let dir = std::fs::canonicalize(&root).unwrap().join("cg-alt");
        std::fs::create_dir(&dir).unwrap();
        if let Some(pid) = pid {
            std::fs::write(dir.join("rebuild.pid"), format!(r#"{{"pid":{pid},"mode":"rebuild"{stamp}}}"#)).unwrap();
        }
        let result = std::panic::catch_unwind(|| {
            assert_eq!(is_rebuild_in_progress_in(&root, Some("cg-alt")), expected, "{name}");
        });
        eprintln!("{name}: {}", if result.is_ok() { "pass" } else { "FAIL" });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
