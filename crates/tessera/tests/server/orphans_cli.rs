//! `tessera orphans --base <ref>` (`cli_host::orphans_command`) over a real git repository and a real index: the
//! text and JSON reports name the one added symbol nothing calls, a missing `--base` and an unknown ref fail on
//! stderr.

use ::cli_host::orphans_command;
use cli_support::ASCII_GLYPHS;
use index::{build_project_index, IndexOptions};
use shared::test_repo::git;
use shared::test_support::TempDir;
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use store::location::database_path;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let code = orphans_command(&argv, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

const UTIL: &str = "export function helper(): number {\n  return 1;\n}\n";
const A: &str = "import { helper } from './util';\n\nexport function useA(): number {\n  return helper();\n}\n";

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Fork __tests__/extensions/queries/orphans-extension.test.ts:53-73 at 4fdda779: C1 (tagged) holds `helper` in
/// src/util.ts, called from src/a.ts; C2 appends the uncalled `lonelyNew` to src/util.ts; then a real index.
fn fixture(label: &str) -> TempDir {
    let tmp = TempDir::new(label);
    let root = tmp.path.as_path();
    git(root, &["init", "-q"]);
    write(root, "src/util.ts", UTIL);
    write(root, "src/a.ts", A);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "C1"]);
    git(root, &["tag", "C1"]);
    write(root, "src/util.ts", &format!("{UTIL}\nexport function lonelyNew(): number {{\n  return 5;\n}}\n"));
    git(root, &["commit", "-q", "-am", "C2: add lonelyNew"]);
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    let built = build_project_index(root, &database_path(root), &options, Duration::ZERO, &mut |_| {}, None)
        .unwrap();
    assert!(built.success, "{built:?}");
    tmp
}

fn short_c1(root: &Path) -> String {
    let output = Command::new("git").args(["rev-parse", "--short=7", "C1"]).current_dir(root).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

// Fork orphans-extension.test.ts:208-218.
#[test]
fn rit_base_text_report_lists_lonely_new() {
    let p = fixture("cli-orphans-text");
    let repo = p.path.to_str().unwrap();
    let (code, out, err) = run(&["--base", "C1", "-p", repo], Path::new("/"));
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let lines: Vec<&str> = out.split('\n').collect();
    assert_eq!(lines[0], format!("orphans — C1...HEAD (merge base {})", short_c1(&p.path)));
    for prefix in ["orphaned unless the guess is right (", "excluded:", "added symbols:"] {
        assert!(lines.iter().any(|line| line.starts_with(prefix)), "{prefix}: {out}");
    }
    // lonelyNew is the one certain orphan: pinned under the exact "orphaned (1)" heading, not the guessed list.
    let heading = lines.iter().position(|line| *line == "orphaned (1)").unwrap_or_else(|| panic!("{out}"));
    let entry = lines[heading + 1];
    assert!(entry.starts_with("  src/util.ts:") && entry.ends_with("  function  lonelyNew"), "{out}");
}

// Fork orphans-extension.test.ts:220-226.
#[test]
fn rit_base_json_report_parses_and_names_lonely_new() {
    let p = fixture("cli-orphans-json");
    let repo = p.path.to_str().unwrap();
    let (code, out, err) = run(&["--base", "C1", "--json", "-p", repo], Path::new("/"));
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["basis"], "C1...HEAD");
    let names: Vec<&str> = report["orphans"].as_array().unwrap().iter().filter_map(|o| o["name"].as_str()).collect();
    assert!(names.contains(&"lonelyNew"), "{out}");
}

// Fork orphans-extension.test.ts:228-233.
#[test]
fn rit_missing_base_names_base_option_on_stderr() {
    let p = fixture("cli-orphans-no-base");
    let repo = p.path.to_str().unwrap();
    let (code, out, err) = run(&["-p", repo], Path::new("/"));
    assert_eq!((code, out.as_str(), err.as_str()), (1, "", "✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD\n"));
}

// Fork orphans-extension.test.ts:235-240.
#[test]
fn rit_unknown_base_is_stderr_and_failure() {
    let p = fixture("cli-orphans-bad-base");
    let repo = p.path.to_str().unwrap();
    let (code, out, err) = run(&["--base", "nope", "-p", repo], Path::new("/"));
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains("nope"), "{err}");
}
