//! Each drive script starts its Rust step as its own ccjin check (jin.toml), so the step leaves a receipt:
//! run-harness.sh runs tessera-parity-normalise, compare.sh tessera-parity-compare, judge-scenarios.sh
//! tessera-parity-scenarios, lang-harness.sh tessera-parity-lang, scorecard-harness.sh tessera-parity-score, done-11.sh
//! tessera-parity-done-11, done-6.sh tessera-parity-done-6, done-9.sh tessera-parity-done-9, and done-13.sh, done-14.sh
//! and done-15.sh tessera-parity-done-13 to 15, each with `ccjin run --live`. The sandbox's fake ccjin logs each call
//! to `<root>/ccjin.log`. A command check whose filter matches no test still exits 0, so each script also fails when
//! its step printed no summary line. scorecard-harness.sh needs labels and examples in its sandbox, so its tests are in
//! scorecard_harness_sh_tests.rs. done-6.sh and done-9.sh start their step through bin/rust-step.sh, which holds their
//! ccjin call and their summary-line guard and is proven here. The six done scripts refuse any TESSERA_BIN that is not
//! a release build before they call ccjin, and their drives need a live server, so the six scripts are proven by their
//! own runs, not here.
use std::fs;

use crate::cleanup::{base_env, build_sandbox, run_sh, set_var, ShRun, FORK_COMMIT};
use crate::test_dir::TestDir;

// lang-harness.sh's exit when every sample is skipped; its Rust step still runs.
const ALL_SKIPPED_EXIT: i32 = 6;

/// Runs `name` with `args` (`<left>` and `<right>` stand for two empty folders, `<log>` for `<root>/step.log`) in a
/// fresh sandbox, with `extra` set in its environment; the sandbox is returned so its ccjin.log can be read.
fn run_script(name: &str, args: &str, extra: &[(&str, &str)]) -> (TestDir, ShRun) {
    let root = TestDir::new("check-ids");
    let commit = build_sandbox(&root.path, &[]);
    let (left, right) = (root.path.join("left"), root.path.join("right"));
    fs::create_dir_all(&left).unwrap();
    fs::create_dir_all(&right).unwrap();
    fs::create_dir_all(root.path.join("work/fork")).unwrap();
    fs::write(root.path.join("work/fork/.parity-built"), FORK_COMMIT).unwrap();
    let (left, right) = (left.display().to_string(), right.display().to_string());
    let log = root.path.join("step.log").display().to_string();
    let args: Vec<&str> = args
        .split(' ')
        .map(|arg| match arg {
            "<left>" => left.as_str(),
            "<right>" => right.as_str(),
            "<log>" => log.as_str(),
            other => other,
        })
        .collect();
    let mut env = base_env(&root.path, &commit);
    for (key, value) in extra {
        set_var(&mut env, key, value);
    }
    let out = run_sh(&root.path.join("crates/tessera/tests/parity/bin").join(name), &args, &env);
    (root, out)
}

#[test]
fn each_drive_script_runs_its_rust_step_as_its_own_ccjin_check() {
    // (script, its arguments, its exit, the call the fake ccjin must log). The sandbox's LANG_TEST_DIR names a folder
    // that does not exist, so lang-harness.sh fork skips every sample and exits 6.
    let cases = [
        ("run-harness.sh", "tessera --only-queries", 0, "run --live tessera-parity-normalise\n"),
        ("compare.sh", "<left> <right>", 0, "run --live tessera-parity-compare\n"),
        ("judge-scenarios.sh", "<left> <right>", 0, "run --live tessera-parity-scenarios\n"),
        ("lang-harness.sh", "fork", ALL_SKIPPED_EXIT, "run --live tessera-parity-lang\n"),
        ("rust-step.sh", "done-6 tessera-parity-done-6 <log>", 0, "run --live tessera-parity-done-6\n"),
        ("rust-step.sh", "done-9 tessera-parity-done-9 <log>", 0, "run --live tessera-parity-done-9\n"),
    ];
    for (name, args, code, expected) in cases {
        let (root, out) = run_script(name, args, &[]);
        assert_eq!(out.code, code, "{name}: {}{}", out.stdout, out.stderr);
        let log = fs::read_to_string(root.path.join("ccjin.log")).unwrap_or_default();
        assert_eq!(log, expected, "{name}");
    }
}

#[test]
fn a_drive_script_whose_step_printed_no_summary_fails() {
    // (script, its arguments, what its stderr must name). FAKE_NO_SUMMARY makes each step exit 0 with no summary line.
    let cases = [
        ("run-harness.sh", "tessera --only-queries", "the normalise step did not run"),
        ("compare.sh", "<left> <right>", "the compare step did not run"),
        ("judge-scenarios.sh", "<left> <right>", "the scenarios step did not run"),
        ("lang-harness.sh", "fork", "the Rust step did not run"),
        ("rust-step.sh", "done-6 tessera-parity-done-6 <log>", "done-6: the Rust step did not run"),
        ("rust-step.sh", "done-9 tessera-parity-done-9 <log>", "done-9: the Rust step did not run"),
    ];
    for (name, args, message) in cases {
        let (_root, out) = run_script(name, args, &[("FAKE_NO_SUMMARY", "1")]);
        assert_eq!(out.code, 1, "{name}: {}{}", out.stdout, out.stderr);
        assert!(out.stderr.contains(message), "{name}: {}", out.stderr);
    }
}
