//! Target-directory isolation across the parity harness and fork build.
use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::cleanup::{base_env, build_sandbox, commit_tree, run_sh, set_var, FORK_COMMIT};
use crate::test_dir::TestDir;

// slow: the sandbox clones a git corpus and runs the harness cleanup lifecycle.
#[test]
fn normalise_does_not_inherit_the_callers_target_dir() {
    let root = TestDir::new("normalise-target-dir");
    let commit = build_sandbox(&root.path, &[]);
    fs::write(root.path.join("crates/tessera/tests/parity/queries.tsv"), "node\tone\tSymbol\n").unwrap();
    fs::create_dir_all(root.path.join("work/fork")).unwrap();
    fs::write(root.path.join("work/fork/.parity-built"), FORK_COMMIT).unwrap();
    let standin = root.path.join("zone-stand-in.sh");
    fs::rename(&standin, standin.with_extension("sh.cleanup")).unwrap();
    fs::write(&standin, r##"#!/bin/sh
case "$1" in
  harness_normalise*) printf '%s\n' "${CARGO_TARGET_DIR-<unset>}" >"$FAKE_DIR/normalise-target" ;;
esac
exec sh "$0.cleanup" "$@"
"##).unwrap();
    let mut env = base_env(&root.path, &commit);
    set_var(&mut env, "CARGO_TARGET_DIR", &root.path.join("caller-target").display().to_string());
    let out = run_sh(&root.path.join("crates/tessera/tests/parity/bin/run-harness.sh"), &["fork", "--only-queries"], &env);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert_eq!(fs::read_to_string(root.path.join("normalise-target")).unwrap().trim(), "<unset>");
}

fn check_fork_build_target(caller_target: Option<&str>) {
    let root = TestDir::new("fork-build-target-dir");
    let corpus_commit = build_sandbox(&root.path, &[]);
    let source = root.path.join("fork-source");
    let fork_commit = commit_tree(&source, &[("scripts/build-kernel.sh", r##"#!/bin/sh
printf 'kernel %s %s\n' "${CARGO_TARGET_DIR-<unset>}" "$OTHER_MARKER" >>"$BUILD_TRACE"
"##)]);
    let bin = root.path.join("fake-bin");
    fs::create_dir_all(&bin).unwrap();
    let npm = bin.join("npm");
    fs::write(&npm, r##"#!/bin/sh
printf 'npm %s %s %s\n' "$1" "${CARGO_TARGET_DIR-<unset>}" "$OTHER_MARKER" >>"$BUILD_TRACE"
"##).unwrap();
    fs::set_permissions(&npm, fs::Permissions::from_mode(0o755)).unwrap();
    let mut env = base_env(&root.path, &corpus_commit);
    set_var(&mut env, "FORK_SOURCE", &source.display().to_string());
    set_var(&mut env, "FORK_COMMIT", &fork_commit);
    set_var(&mut env, "PATH", &format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default()));
    set_var(&mut env, "BUILD_TRACE", &root.path.join("build-trace").display().to_string());
    set_var(&mut env, "OTHER_MARKER", "preserved");
    if let Some(value) = caller_target {
        set_var(&mut env, "CARGO_TARGET_DIR", value);
    }
    let out = run_sh(&root.path.join("crates/tessera/tests/parity/bin/prepare-fork.sh"), &[], &env);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    let target = root.path.join("work/fork/codegraph-kernel/target");
    assert_eq!(fs::read_to_string(root.path.join("build-trace")).unwrap(), format!(
        "npm ci {0} preserved\nnpm run {0} preserved\nkernel {0} preserved\n", target.display()
    ));
}

// slow: the sandbox creates and clones local git fixtures.
#[test]
fn fork_build_sets_target_when_caller_left_it_unset() {
    check_fork_build_target(None);
}

// slow: the sandbox creates and clones local git fixtures.
#[test]
fn fork_build_overrides_an_unrelated_caller_target() {
    check_fork_build_target(Some("/unrelated/caller-target"));
}
