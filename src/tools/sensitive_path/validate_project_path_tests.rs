//! Real-home project validation without relying on home contents.

use std::path::Path;

use super::validate_project_path;
use crate::shared::test_support::TempDir;

// fork security.test.ts:422-425.
#[test]
fn system_directory_is_refused() {
    assert_eq!(validate_project_path(Path::new("/etc")), Some("Refusing to operate on sensitive system directory: /etc".into()));
}

// fork security.test.ts:427-433.
#[test]
fn ordinary_temp_directory_is_allowed() {
    let dir = TempDir::new("validate-real-home");
    assert_eq!(validate_project_path(&dir.path), None);
}
