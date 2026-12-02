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

#[cfg(windows)]
#[test]
fn an_existing_path_on_windows_is_its_plain_realpath() {
    let tmp = TempDir::new("canon-plain");
    let got = canonical_path(&tmp.path);
    let got = got.to_string_lossy();
    let verbatim = std::fs::canonicalize(&tmp.path).unwrap();
    let verbatim = verbatim.to_string_lossy();
    assert!(verbatim.starts_with(r"\\?\"), "{verbatim}");
    assert!(!got.starts_with(r"\\?\") && !got.starts_with(r"\\.\"), "{got}");
    assert_eq!(got, &verbatim[4..]);
    let b = got.as_bytes();
    assert!(b[0].is_ascii_alphabetic() && &b[1..3] == b":\\", "{got}");
}

#[test]
fn a_missing_path_is_the_normalised_absolute_path() {
    let tmp = TempDir::new("canon-missing");
    assert_eq!(canonical_path(&tmp.join("gone/./x/..")), tmp.join("gone"));
}
