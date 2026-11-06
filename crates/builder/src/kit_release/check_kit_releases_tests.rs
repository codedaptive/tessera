use std::path::{Path, PathBuf};

use super::check_kit_releases;
use ::repo_state::git::fake_git::FakeGit;
use ::repo_state::GitAnswer;

fn tags(names: &[&str]) -> GitAnswer {
    let lines: Vec<String> =
        names.iter().map(|t| format!("0123456789abcdef0123456789abcdef01234567\trefs/tags/{t}")).collect();
    GitAnswer::Ok(lines.join("\n"))
}

fn ls_remote_call(path: &str) -> (PathBuf, Vec<String>) {
    (PathBuf::from(path), vec!["ls-remote".into(), "--tags".into(), "origin".into()])
}

#[test]
fn reports_newer_published_tag_with_build_metadata() {
    let git = FakeGit::new(|_: &Path, _: &[&str]| tags(&["v1.1.0+build.1", "v1.2.0+build.7"]));
    assert_eq!(
        check_kit_releases(&git, "a|v1.1.0+build.1|/r/a"),
        Ok("a: newer than v1.1.0+build.1: v1.2.0+build.7".to_string())
    );
    assert_eq!(*git.calls.borrow(), [ls_remote_call("/r/a")]);
}

#[test]
fn no_entries_is_ok_and_asks_git_nothing() {
    let git = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Unavailable);
    assert_eq!(check_kit_releases(&git, ""), Ok("no Kit repositories recorded".to_string()));
    assert!(git.calls.borrow().is_empty());
}

#[test]
fn each_entry_asks_its_own_checkout_for_its_tags_in_order() {
    let git = FakeGit::new(|cwd: &Path, _: &[&str]| match cwd.to_str() {
        Some("/r/a") => tags(&["v1.0.0", "v1.2.0", "v1.3.0", "v1.3.0^{}"]),
        _ => tags(&["v2.0.0"]),
    });
    assert_eq!(
        check_kit_releases(&git, "a|v1.0.0|/r/a;b|v2.0.0|/r/b"),
        Ok("a: newer than v1.0.0: v1.2.0, v1.3.0; b: none newer than v2.0.0".to_string())
    );
    assert_eq!(*git.calls.borrow(), [ls_remote_call("/r/a"), ls_remote_call("/r/b")]);
}

#[test]
fn git_unavailable_on_one_entry_is_an_error_and_the_next_is_still_asked() {
    let git = FakeGit::new(|cwd: &Path, _: &[&str]| match cwd.to_str() {
        Some("/r/a") => GitAnswer::Unavailable,
        _ => tags(&["v2.1.0"]),
    });
    assert_eq!(
        check_kit_releases(&git, "a|v1.0.0|/r/a;b|v2.0.0|/r/b"),
        Err("a: git unavailable; b: newer than v2.0.0: v2.1.0".to_string())
    );
    assert_eq!(git.calls.borrow().len(), 2);
}

#[test]
fn git_exiting_non_zero_names_the_status_and_stderr_first_line_and_the_next_is_still_asked() {
    let git = FakeGit::new(|cwd: &Path, _: &[&str]| match cwd.to_str() {
        Some("/r/b") => GitAnswer::Exit {
            status: Some(128),
            stderr: "fatal: 'origin' does not appear to be a git repository\nfatal: Could not read from remote.\n".into(),
        },
        _ => tags(&["v1.0.0"]),
    });
    assert_eq!(
        check_kit_releases(&git, "a|v1.0.0|/r/a;b|v2.0.0|/r/b;c|v1.0.0|/r/c"),
        Err("a: none newer than v1.0.0; b: git exited 128: fatal: 'origin' does not appear to be a git repository; \
             c: none newer than v1.0.0"
            .to_string())
    );
    assert_eq!(git.calls.borrow().len(), 3);
}

#[test]
fn a_bad_entry_is_an_error_line_and_the_good_entries_are_still_checked() {
    let git = FakeGit::new(|_: &Path, _: &[&str]| tags(&["v1.0.0"]));
    let report = check_kit_releases(&git, "a|v1.0.0|/r/a;broken;b|v1.0.0|/r/b").expect_err("a bad entry fails");
    assert!(report.starts_with("a: none newer than v1.0.0; "), "{report:?}");
    assert!(report.contains("broken"), "{report:?} names the bad entry");
    assert!(report.ends_with("; b: none newer than v1.0.0"), "{report:?}");
    assert_eq!(*git.calls.borrow(), [ls_remote_call("/r/a"), ls_remote_call("/r/b")]);
}

#[test]
fn an_unknown_release_is_an_error_line_naming_the_repository() {
    let git = FakeGit::new(|_: &Path, _: &[&str]| tags(&["v1.0.0"]));
    let report = check_kit_releases(&git, "a|unknown|/r/a;b|v1.0.0|/r/b").expect_err("unknown release fails");
    let lines: Vec<&str> = report.split("; ").collect();
    assert_eq!(lines.len(), 2, "{report:?}");
    assert!(lines[0].starts_with("a: ") && lines[0].contains("unknown"), "{report:?}");
    assert_eq!(lines[1], "b: none newer than v1.0.0");
}
