//! Tests of `is_rebuild_in_progress_in` for a named folder: hand-written `rebuild.pid` records in a temp root. The
//! live other process is the test runner's parent, which outlives the test and is not this process.

use repo_state::git::temp_dir;
use shared::test_pids::dead_pid;

use super::is_rebuild_in_progress_in;

#[test]
fn is_rebuild_in_progress_in_is_another_live_holder_of_the_named_folder() {
    let rows: [(&str, Option<u32>, bool); 4] = [
        ("this process", Some(std::process::id()), false),
        ("a dead process", Some(dead_pid()), false),
        ("another live process", Some(std::os::unix::process::parent_id()), true),
        ("no record", None, false),
    ];
    for (name, pid, expected) in rows {
        let root = temp_dir("rebuild-in");
        let dir = std::fs::canonicalize(&root).unwrap().join("cg-alt");
        std::fs::create_dir(&dir).unwrap();
        if let Some(pid) = pid {
            std::fs::write(dir.join("rebuild.pid"), format!(r#"{{"pid":{pid},"mode":"rebuild"}}"#)).unwrap();
        }
        assert_eq!(is_rebuild_in_progress_in(&root, Some("cg-alt")), expected, "{name}");
    }
}
