//! Tests of `remove_staged`: unit cases.

use repo_state::git::temp_dir;
use super::remove_staged::remove_staged;

#[test]
fn s124_remove_staged_removes_only_staged_and_side_files() {
    let root = temp_dir("remove-staged");
    for name in ["stage", "stage-wal", "stage-shm", "stage-journal", "foreign"] {
        std::fs::write(root.join(name), name).unwrap();
    }
    remove_staged(&root.join("stage"));
    for name in ["stage", "stage-wal", "stage-shm", "stage-journal"] {
        assert!(!root.join(name).exists(), "{name}");
    }
    assert_eq!(std::fs::read(root.join("foreign")).unwrap(), b"foreign");
}
