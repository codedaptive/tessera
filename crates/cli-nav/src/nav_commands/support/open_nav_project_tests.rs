//! The fork's `openIndexToRead` (`codegraph.ts:390-398`): the index opened to read, and while another process
//! rebuilds it, the rebuild warning on stderr so a `--json` answer on stdout stays parseable.

use super::open_nav_project;
use ::cli_support::UNICODE_GLYPHS;
use ::host_lock::writer::writer_pid_path;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::test_support::TempDir;
use ::shared::Language;
use ::shared::PROGRAM_NAME;
use ::tool_support::project::test_project::TestProject;
use std::path::Path;

/// Whether it opened (and closed again), and what it wrote to stderr.
fn open(root: &Path) -> (bool, String) {
    let mut err = Vec::new();
    let ok = open_nav_project(root, &UNICODE_GLYPHS, &mut err).is_ok_and(|project| project.close().is_ok());
    (ok, String::from_utf8(err).unwrap())
}

#[test]
fn an_index_opens_with_nothing_said() {
    let project = TestProject::new("nav-open", &[("a.ts", Language::Typescript, 2)], false);
    assert_eq!(open(project.root()), (true, String::new()));
}

#[test]
fn a_rebuild_in_another_live_process_is_warned_about_on_stderr() {
    let project = TestProject::new("nav-open-rebuild", &[("a.ts", Language::Typescript, 2)], false);
    // The test runner's parent: alive, and not this process (a lock of its own is not "another process").
    let pid = std::os::unix::process::parent_id();
    let lock = writer_pid_path(project.root(), REBUILD_LOCK_FILE);
    std::fs::write(&lock, serde_json::json!({"pid": pid, "mode": "rebuild"}).to_string()).unwrap();
    let warning = format!(
        "{} An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n",
        UNICODE_GLYPHS.warn
    );
    assert_eq!(open(project.root()), (true, warning));
}

#[test]
fn a_folder_without_an_index_is_an_error_and_says_nothing() {
    let tmp = TempDir::new("nav-open-none");
    assert_eq!(open(&tmp.path), (false, String::new()));
}
