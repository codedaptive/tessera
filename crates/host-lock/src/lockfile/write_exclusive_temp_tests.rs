use super::write_exclusive_temp;
use ::shared::test_repo::TempDir;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[test]
fn writes_a_fresh_private_file_beside_the_target_each_call() {
    let tmp = TempDir::new("excl-temp");
    let target = tmp.join("server.pid");
    let a = write_exclusive_temp(&target, "one").unwrap();
    let b = write_exclusive_temp(&target, "two").unwrap();
    assert_ne!(a, b);
    assert_eq!(a.parent(), Some(tmp.path.as_path()));
    assert!(a.to_str().unwrap().starts_with(target.to_str().unwrap()));
    assert_eq!(std::fs::read_to_string(&a).unwrap(), "one");
    #[cfg(unix)]
    assert_eq!(
        std::fs::metadata(&b).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(!target.exists());
}
