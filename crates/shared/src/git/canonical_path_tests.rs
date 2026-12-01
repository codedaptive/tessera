use super::canonical_path;
use crate::test_repo::TempDir;

#[cfg(unix)]
#[test]
fn an_existing_path_is_its_realpath() {
    let tmp = TempDir::new("canon-real");
    std::fs::create_dir(tmp.join("real")).unwrap();
    std::os::unix::fs::symlink(tmp.join("real"), tmp.join("link")).unwrap();
    assert_eq!(canonical_path(&tmp.join("link")), tmp.join("real"));
    assert_eq!(canonical_path(&tmp.join("real/../real")), tmp.join("real"));
}

#[test]
fn a_missing_path_is_the_normalised_absolute_path() {
    let tmp = TempDir::new("canon-missing");
    assert_eq!(canonical_path(&tmp.join("gone/./x/..")), tmp.join("gone"));
}
