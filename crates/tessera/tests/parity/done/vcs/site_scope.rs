//! Sorts a source file into production, test or build code by its path.
use super::Scope;

/// The scope of the file at repo-relative `path`. Build: a file named build.rs. Test: a `tests` folder, a
/// `test_support` or `test-support` folder, a file named `*_tests.rs`, test_repo.rs, test_support.rs or
/// `*_test_support.rs`. Anything else is Production.
pub fn site_scope(path: &str) -> Scope {
    let mut segments = path.split('/');
    let name = segments.next_back().unwrap_or_default();
    if name == "build.rs" {
        return Scope::Build;
    }
    let test_folder = segments.any(|s| matches!(s, "tests" | "test_support" | "test-support"));
    let test_file = name.ends_with("_tests.rs")
        || name.ends_with("_test_support.rs")
        || matches!(name, "test_repo.rs" | "test_support.rs");
    if test_folder || test_file {
        Scope::Test
    } else {
        Scope::Production
    }
}
