//! The fork's `openIndexToRead` (`codegraph.ts:390-398`): the index opened to read. The rebuild warning it prints
//! is proved in `warn_rebuild_in_progress_tests.rs`.

use super::open_nav_project;
use ::cli_support::UNICODE_GLYPHS;
use ::shared::test_support::TempDir;
use ::shared::Language;
use ::tool_support::project::test_project::TestProject;
use std::path::Path;

/// Whether it opened (and closed again), and what it wrote to stderr.
fn open(root: &Path) -> (bool, String) {
    let mut err = Vec::new();
    let ok = open_nav_project(root, &UNICODE_GLYPHS, &mut err).is_ok_and(|project| project.close().is_ok());
    (ok, String::from_utf8(err).unwrap())
}

#[test]
fn rit_an_index_opens_with_nothing_said() {
    let project = TestProject::new("nav-open", &[("a.ts", Language::Typescript, 2)], false);
    assert_eq!(open(project.root()), (true, String::new()));
}

#[test]
fn rit_a_folder_without_an_index_is_an_error_and_says_nothing() {
    let tmp = TempDir::new("nav-open-none");
    assert_eq!(open(&tmp.path), (false, String::new()));
}
