use super::create_lock_file;
use ::shared::test_repo::TempDir;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[cfg(unix)]
#[test]
fn only_the_first_create_wins_and_leaves_the_whole_record_and_no_temp_file() {
    let tmp = TempDir::new("create-lock");
    let lock = tmp.join("writer.pid");
    assert!(create_lock_file(&lock, "first\n").unwrap());
    assert!(!create_lock_file(&lock, "second\n").unwrap());
    assert_eq!(std::fs::read_to_string(&lock).unwrap(), "first\n");
    let mode = std::fs::metadata(&lock).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert_eq!(std::fs::read_dir(&tmp.path).unwrap().count(), 1);
}

#[test]
fn a_missing_directory_is_an_error() {
    let tmp = TempDir::new("create-lock-missing");
    assert!(create_lock_file(&tmp.join("no/such/writer.pid"), "x").is_err());
}
