//! bin/prepare-upstream.sh, driven with a fake `npm` first on PATH: the fake logs its arguments (one per line) to
//! `fake/npm.log` and, unless `fake/fail` exists, writes the package (package.json with the version in `fake/version`,
//! else 1.6.7, and npm-shim.js) under its --prefix.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::cleanup::{run_sh, ShRun};
use crate::test_dir::TestDir;

const FAKE_NPM: &str = r#"#!/bin/sh
d='@DIR@'
for a in "$@"; do echo "$a"; done >>"$d/npm.log"
[ -f "$d/fail" ] && { echo "npm ERR! fake failure"; exit 1; }
while [ $# -gt 0 ]; do [ "$1" = --prefix ] && prefix=$2; shift; done
pkg="$prefix/node_modules/@colbymchenry/codegraph"
mkdir -p "$pkg"
echo "{\"version\":\"$(cat "$d/version" 2>/dev/null || echo 1.6.7)\"}" >"$pkg/package.json"
: >"$pkg/npm-shim.js"
"#;

fn new_root(label: &str) -> TestDir {
    let root = TestDir::new(label);
    let fake = root.path.join("fake");
    root.write("fake/npm", &FAKE_NPM.replace("@DIR@", &fake.display().to_string()));
    fs::set_permissions(fake.join("npm"), fs::Permissions::from_mode(0o755)).unwrap();
    root
}

fn prepare(root: &TestDir) -> ShRun {
    let path = format!("{}:{}", root.path.join("fake").display(), std::env::var("PATH").unwrap());
    let env = [
        ("PATH".to_string(), path),
        ("PARITY_WORK".to_string(), root.path.join("work").display().to_string()),
    ];
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/bin/prepare-upstream.sh");
    run_sh(&script, &[], &env)
}

#[test]
fn a_fresh_install_runs_npm_into_its_own_folder_and_marks_the_version() {
    let root = new_root("upstream-fresh");
    let dest = root.path.join("work/upstream").display().to_string();
    let cache = root.path.join("work/npm-cache").display().to_string();
    let run = prepare(&root);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let want = format!(
        "install\n--prefix\n{dest}\n--cache\n{cache}\n\
         --ignore-scripts\n--no-audit\n--no-fund\n--no-save\n@colbymchenry/codegraph@1.6.7\n"
    );
    assert_eq!(root.read("fake/npm.log"), want);
    assert!(root.path.join("work/upstream/package.json").is_file());
    assert_eq!(root.read("work/upstream/.parity-installed"), "1.6.7\n");
    assert!(run.stdout.contains("1dd70eb2f9987e2110f8962557f467f6107a94ae"), "{}", run.stdout);
}

#[test]
fn a_second_run_does_not_call_npm_again() {
    let root = new_root("upstream-again");
    for _ in 0..2 {
        let run = prepare(&root);
        assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    }
    assert_eq!(root.read("fake/npm.log").lines().filter(|l| *l == "install").count(), 1);
}

#[test]
fn a_failed_or_wrong_install_exits_1_without_a_marker() {
    // (fake file, its text, what stderr must name)
    let cases = [("fail", "", "npm ERR! fake failure"), ("version", "1.6.6", "1.6.6")];
    for (file, text, named) in cases {
        let root = new_root("upstream-bad");
        root.write(&format!("fake/{file}"), text);
        let run = prepare(&root);
        assert_eq!(run.code, 1, "{file}: {}{}", run.stdout, run.stderr);
        assert!(run.stderr.contains(named), "{file}: stderr does not name {named}: {}", run.stderr);
        assert!(!root.path.join("work/upstream/.parity-installed").exists(), "{file}: marker written");
    }
}
