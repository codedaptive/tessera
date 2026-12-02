//! A real path is the canonical folder; a missing path has none.

use super::native_real_path::native_real_path;
use crate::test_support::TempDir;

#[cfg(unix)]
#[test]
fn an_existing_folder_resolves_and_a_missing_one_does_not() {
    let dir = TempDir::new("native-real-path");
    std::fs::create_dir(dir.join("sub")).unwrap();
    // TempDir's path is canonical, so `sub/..` under it really names that path.
    assert_eq!(native_real_path(&dir.join("sub/..")), Some(dir.path.clone()));
    assert_eq!(native_real_path(&dir.join("missing")), None);
}
