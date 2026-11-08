//! The system set includes the filesystem's canonical root spellings.

use std::fs;

use super::fold_path_case::fold_path_case;
use super::sensitive_system_paths::sensitive_system_paths;

#[test]
fn includes_resolvable_system_roots() {
    for path in ["/", "/etc", "/tmp", "/var"] {
        if let Ok(real) = fs::canonicalize(path) {
            assert!(sensitive_system_paths().contains(&fold_path_case(&real.to_string_lossy())));
        }
    }
    assert!(std::ptr::eq(sensitive_system_paths(), sensitive_system_paths()));
}
