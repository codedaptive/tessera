//! Real-home sensitive-directory refusal without relying on home contents.

use std::path::Path;

use super::sensitive_directory_refusal;
use crate::shared::test_support::TempDir;

// fork security.test.ts:422-425; utils.ts:363-388.
#[test]
fn system_directory_is_refused() {
    assert_eq!(sensitive_directory_refusal(Path::new("/etc")), Some("Refusing to operate on sensitive system directory: /etc".into()));
}

// fork security.test.ts:427-433; utils.ts:363-397.
#[test]
fn ordinary_temp_directory_is_allowed() {
    let dir = TempDir::new("refusal-real-home");
    assert_eq!(sensitive_directory_refusal(&dir.path), None);
}
