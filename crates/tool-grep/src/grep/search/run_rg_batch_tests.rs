use super::{grep_error::GrepError, run_rg_batch::run_rg_batch};
use crate::shared::test_support::TempDir;
use std::os::unix::fs::PermissionsExt;

fn script(dir: &TempDir, body: &str) -> String {
    let path = dir.join("fake-rg");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn exit_two_with_summary_counts_unreadable_and_filters_foreign_hits() {
    let dir = TempDir::new("rg-summary");
    let rg = script(&dir, "printf '%s\\n' '{\"type\":\"match\",\"data\":{\"path\":{\"text\":\"other\"},\"lines\":{\"text\":\"leak\\n\"},\"line_number\":1,\"submatches\":[]}}' '{\"type\":\"summary\",\"data\":{\"stats\":{\"searches\":1}}}'; exit 2");
    let mut hits = Vec::new();
    let unreadable = run_rg_batch(&rg, &dir.path, &[], &["a".into(), "b".into()], |hit| {
        hits.push(hit)
    })
    .unwrap();
    assert_eq!(unreadable, 1);
    assert!(hits.is_empty());
}

#[test]
fn regex_refusal_is_pattern_error_with_rg_prefix_removed() {
    let dir = TempDir::new("rg-regex");
    let rg = script(&dir, "echo 'rg: regex rejected' >&2; exit 2");
    match run_rg_batch(&rg, &dir.path, &[], &["a".into()], |_| {}) {
        Err(GrepError::Pattern(message)) => assert_eq!(message, "regex rejected"),
        _ => panic!("expected Pattern"),
    }
}

#[test]
fn other_exit_is_failed_with_stderr_or_exit_code() {
    let dir = TempDir::new("rg-failed");
    let rg = script(&dir, "echo 'rg: permission denied' >&2; exit 3");
    match run_rg_batch(&rg, &dir.path, &[], &["a".into()], |_| {}) {
        Err(GrepError::Failed(message)) => assert_eq!(message, "ripgrep failed: permission denied"),
        _ => panic!("expected Failed"),
    }
    let rg = script(&dir, "exit 7");
    match run_rg_batch(&rg, &dir.path, &[], &["a".into()], |_| {}) {
        Err(GrepError::Failed(message)) => {
            assert_eq!(message, "ripgrep failed: rg exited with code 7")
        }
        _ => panic!("expected Failed"),
    }
}

#[test]
fn non_json_is_rejected_with_json_quoted_output() {
    let dir = TempDir::new("rg-non-json");
    let rg = script(&dir, "printf 'not json\\n'");
    match run_rg_batch(&rg, &dir.path, &[], &["a".into()], |_| {}) {
        Err(GrepError::Failed(message)) => assert_eq!(
            message,
            "ripgrep printed output that is not its JSON: \"not json\""
        ),
        _ => panic!("expected Failed"),
    }
}

#[test]
fn exit_zero_without_summary_returns_match_and_no_unreadable_files() {
    let dir = TempDir::new("rg-exit-zero");
    let rg = script(&dir, "printf '%s\\n' '{\"type\":\"match\",\"data\":{\"path\":{\"text\":\"a\"},\"lines\":{\"text\":\"needle\\n\"},\"line_number\":1,\"submatches\":[{\"start\":0,\"end\":6}]}}'; exit 0");
    let mut hits = Vec::new();
    let unreadable =
        run_rg_batch(&rg, &dir.path, &[], &["a".into()], |hit| hits.push(hit)).unwrap();
    assert_eq!(unreadable, 0);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].path, "a");
    assert_eq!(hits[0].line, 1);
    assert_eq!(hits[0].text, "needle");
    assert_eq!(hits[0].column, Some(0));
}

#[test]
fn exit_one_without_summary_returns_no_hits_or_unreadable_files() {
    let dir = TempDir::new("rg-exit-one");
    let rg = script(&dir, "exit 1");
    let mut hits = Vec::new();
    let unreadable =
        run_rg_batch(&rg, &dir.path, &[], &["a".into()], |hit| hits.push(hit)).unwrap();
    assert_eq!(unreadable, 0);
    assert!(hits.is_empty());
}

#[test]
fn drains_large_stderr_before_reading_summary_without_deadlock() {
    let dir = TempDir::new("rg-stderr-pipe");
    let rg = script(&dir, "dd if=/dev/zero bs=1024 count=256 2>/dev/null | cat >&2; printf '%s\\n' '{\"type\":\"summary\",\"data\":{\"stats\":{\"searches\":1}}}'; exit 2");
    let mut hits = Vec::new();
    let unreadable = run_rg_batch(&rg, &dir.path, &[], &["a".into(), "b".into()], |hit| {
        hits.push(hit)
    })
    .unwrap();
    assert_eq!(unreadable, 1);
    assert!(hits.is_empty());
}

#[test]
fn missing_program_has_actionable_error() {
    let dir = TempDir::new("rg-missing");
    let path = dir.join("no-rg");
    let rg = path.to_str().unwrap();
    match run_rg_batch(rg, &dir.path, &[], &["a".into()], |_| {}) {
        Err(GrepError::RgMissing(message)) => assert_eq!(
            message,
            format!("ripgrep not found (\"{rg}\") — install rg or set CODEGRAPH_RG to its path")
        ),
        _ => panic!("expected RgMissing"),
    }
}
