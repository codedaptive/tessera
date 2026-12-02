#![cfg(unix)]

use super::ensure_state_dir;
use ::shared::test_repo::TempDir;
use std::os::unix::fs::PermissionsExt;

#[test]
fn creates_the_directory_and_its_parents_private_to_the_user() {
    let tmp = TempDir::new("ensure-state");
    let dir = tmp.join("a/state");
    ensure_state_dir(&dir).unwrap();
    let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
    assert_eq!(mode & 0o077, 0, "{mode:o}");
    ensure_state_dir(&dir).unwrap();
}
