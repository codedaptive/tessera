//! The harness's three make calls pass `GROUP=integration` (parity-counted-run-hygiene U1, 95fdc6b4): without it the
//! real `zone-test-one` on a tests/ target runs no test and passes, so normalise, compare and judge would do nothing.
//! The sandbox's make acts only with `GROUP=integration` (install_group_make); each script must reach it.
use std::fs;
use std::path::Path;

use crate::cleanup::{base_env, build_sandbox, run_sh};
use crate::install_group_make::install_group_make;
use crate::test_dir::TestDir;

fn script(root: &Path, name: &str) -> std::path::PathBuf {
    root.join("crates/tessera/tests/parity/bin").join(name)
}

fn make_log(root: &Path) -> String {
    fs::read_to_string(root.join("make.log")).unwrap_or_default()
}

/// Two empty answer folders under the sandbox, as compare and judge-scenarios read them.
fn sides(root: &Path) -> (String, String) {
    let (left, right) = (root.join("left"), root.join("right"));
    fs::create_dir_all(&left).unwrap();
    fs::create_dir_all(&right).unwrap();
    (left.display().to_string(), right.display().to_string())
}

#[test]
fn run_harness_normalises_through_make_with_group_integration() {
    let root = TestDir::new("group-run-harness");
    let commit = build_sandbox(&root.path, &[]);
    install_group_make(&root.path);
    let out = run_sh(&script(&root.path, "run-harness.sh"), &["tessera", "--only-queries"], &base_env(&root.path, &commit));
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert_eq!(make_log(&root.path), "integration harness_normalise -- --ignored --nocapture\n");
}

#[test]
fn compare_runs_its_rust_step_through_make_with_group_integration() {
    let root = TestDir::new("group-compare");
    let commit = build_sandbox(&root.path, &[]);
    install_group_make(&root.path);
    let (left, right) = sides(&root.path);
    let out = run_sh(&script(&root.path, "compare.sh"), &[&left, &right], &base_env(&root.path, &commit));
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert_eq!(make_log(&root.path), "integration harness_compare -- --ignored --nocapture\n");
}

#[test]
fn judge_scenarios_runs_its_rust_step_through_make_with_group_integration() {
    let root = TestDir::new("group-judge");
    let commit = build_sandbox(&root.path, &[]);
    install_group_make(&root.path);
    let (left, right) = sides(&root.path);
    let out = run_sh(&script(&root.path, "judge-scenarios.sh"), &[&left, &right], &base_env(&root.path, &commit));
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert_eq!(make_log(&root.path), "integration harness_scenarios -- --ignored --nocapture\n");
}
