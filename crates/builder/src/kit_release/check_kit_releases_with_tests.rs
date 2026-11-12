use std::cell::RefCell;
use std::path::{Path, PathBuf};

use super::check_kit_releases_with;
use ::repo_state::VcsError;

fn tags(names: &[&str]) -> String {
    names
        .iter()
        .map(|tag| format!("0123456789abcdef0123456789abcdef01234567\trefs/tags/{tag}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn check(
    repos: &str,
    answer: impl Fn(&Path) -> Result<String, VcsError>,
) -> (Result<String, String>, Vec<PathBuf>) {
    let calls = RefCell::new(Vec::new());
    let report = check_kit_releases_with(
        &|dir| {
            calls.borrow_mut().push(dir.to_path_buf());
            answer(dir)
        },
        repos,
    );
    (report, calls.into_inner())
}

#[test]
fn reports_newer_published_tag_with_build_metadata() {
    let (report, calls) = check("a|v1.1.0+build.1|/r/a", |_| {
        Ok(tags(&["v1.1.0+build.1", "v1.2.0+build.7"]))
    });
    assert_eq!(report, Ok("a: newer than v1.1.0+build.1: v1.2.0+build.7".to_string()));
    assert_eq!(calls, [PathBuf::from("/r/a")]);
}

#[test]
fn no_entries_is_ok_and_asks_for_no_tags() {
    let (report, calls) = check("", |_| Err(VcsError::Unavailable));
    assert_eq!(report, Ok("no Kit repositories recorded".to_string()));
    assert!(calls.is_empty());
}

#[test]
fn each_entry_asks_its_own_checkout_for_its_tags_in_order() {
    let (report, calls) = check("a|v1.0.0|/r/a;b|v2.0.0|/r/b", |dir| match dir.to_str() {
        Some("/r/a") => Ok(tags(&["v1.0.0", "v1.2.0", "v1.3.0", "v1.3.0^{}"])),
        _ => Ok(tags(&["v2.0.0"])),
    });
    assert_eq!(report, Ok("a: newer than v1.0.0: v1.2.0, v1.3.0; b: none newer than v2.0.0".to_string()));
    assert_eq!(calls, [PathBuf::from("/r/a"), PathBuf::from("/r/b")]);
}

#[test]
fn git_unavailable_on_one_entry_is_an_error_and_the_next_is_still_asked() {
    let (report, calls) = check("a|v1.0.0|/r/a;b|v2.0.0|/r/b", |dir| match dir.to_str() {
        Some("/r/a") => Err(VcsError::Unavailable),
        _ => Ok(tags(&["v2.1.0"])),
    });
    assert_eq!(report, Err("a: git unavailable; b: newer than v2.0.0: v2.1.0".to_string()));
    assert_eq!(calls, [PathBuf::from("/r/a"), PathBuf::from("/r/b")]);
}

#[test]
fn git_failure_names_the_status_and_first_stderr_line_and_the_next_is_still_asked() {
    let (report, calls) = check("a|v1.0.0|/r/a;b|v2.0.0|/r/b;c|v1.0.0|/r/c", |dir| match dir.to_str() {
        Some("/r/b") => Err(VcsError::Failed(
            "128: fatal: 'origin' does not appear to be a git repository".into(),
        )),
        _ => Ok(tags(&["v1.0.0"])),
    });
    assert_eq!(
        report,
        Err("a: none newer than v1.0.0; b: git exited 128: fatal: 'origin' does not appear to be a git repository; \
             c: none newer than v1.0.0"
            .to_string())
    );
    assert_eq!(calls, [PathBuf::from("/r/a"), PathBuf::from("/r/b"), PathBuf::from("/r/c")]);
}

#[test]
fn git_failure_with_signal_keeps_the_failure_message() {
    let (report, calls) = check("a|v1.0.0|/r/a", |_| Err(VcsError::Failed("signal: terminated".into())));
    assert_eq!(report, Err("a: git exited signal: terminated".to_string()));
    assert_eq!(calls, [PathBuf::from("/r/a")]);
}

#[test]
fn not_a_working_copy_is_an_error_and_the_next_is_still_asked() {
    let (report, calls) = check("a|v1.0.0|/r/a;b|v1.0.0|/r/b", |dir| match dir.to_str() {
        Some("/r/a") => Err(VcsError::NotAWorkingCopy),
        _ => Ok(tags(&["v1.0.0"])),
    });
    assert_eq!(report, Err("a: not a working copy; b: none newer than v1.0.0".to_string()));
    assert_eq!(calls, [PathBuf::from("/r/a"), PathBuf::from("/r/b")]);
}

#[test]
fn a_bad_entry_is_an_error_line_and_the_good_entries_are_still_checked() {
    let (report, calls) = check("a|v1.0.0|/r/a;broken;b|v1.0.0|/r/b", |_| Ok(tags(&["v1.0.0"])));
    assert_eq!(
        report,
        Err("a: none newer than v1.0.0; invalid Kit repository entry: broken; b: none newer than v1.0.0".to_string())
    );
    assert_eq!(calls, [PathBuf::from("/r/a"), PathBuf::from("/r/b")]);
}

#[test]
fn an_unknown_release_is_an_error_line_naming_the_repository() {
    let (report, calls) = check("a|unknown|/r/a;b|v1.0.0|/r/b", |_| Ok(tags(&["v1.0.0"])));
    assert_eq!(report, Err("a: invalid Kit release: unknown; b: none newer than v1.0.0".to_string()));
    assert_eq!(calls, [PathBuf::from("/r/a"), PathBuf::from("/r/b")]);
}
