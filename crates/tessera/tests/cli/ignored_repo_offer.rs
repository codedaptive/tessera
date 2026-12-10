//! The init and index offer for nested git repositories excluded by the super-repository's .gitignore.

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use ::shared::test_support::TempDir;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}: {status}");
}

fn fixture(with_nodes: bool) -> (TempDir, PathBuf) {
    let dir = TempDir::new("ignored-repo-offer");
    let root = dir.path.join("repo");
    std::fs::create_dir(&root).unwrap();
    git(&root, &["init", "-q"]);
    std::fs::write(root.join(".gitignore"), "child/\n").unwrap();
    if with_nodes {
        std::fs::write(root.join("main.ts"), "export function main() { return 1; }\n").unwrap();
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "init"]);
    let child = root.join("child");
    std::fs::create_dir(&child).unwrap();
    git(&child, &["init", "-q"]);
    std::fs::write(child.join("a.ts"), "export const a = 1;\n").unwrap();
    (dir, root)
}

fn init(server: &Server, root: &Path) -> Output {
    let output = server.command(root)
        .env_remove("CODEGRAPH_DIR")
        .env("CODEGRAPH_ASCII", "1")
        .env("NO_COLOR", "1")
        .args(["init", "-y"])
        .arg(root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&output.stderr));
    output
}

#[test]
fn zit_init_on_an_empty_super_repo_warns_and_prints_the_include_ignored_hint() {
    let _slot = process_slot(false);
    let (_dir, root) = fixture(false);
    let server = Server::outside_root();
    let output = init(&server, &root);
    let stdout = String::from_utf8(output.stdout).unwrap();
    for line in [
        "Your .gitignore excludes a nested git repository here, so it was not indexed: child.",
        "If it's your code, add it to codegraph.json and re-index:",
        "  { \"includeIgnored\": [\"/child/\"] }",
    ] {
        assert!(stdout.contains(line), "missing {line:?} in {stdout:?}");
    }
    assert!(!root.join("codegraph.json").exists());
}

#[test]
fn zit_init_that_indexed_nodes_prints_no_offer() {
    let _slot = process_slot(false);
    let (_dir, root) = fixture(true);
    let server = Server::outside_root();
    let output = init(&server, &root);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("Your .gitignore excludes"), "init: {stdout}");
}

#[test]
fn zit_index_that_indexed_nodes_prints_no_offer() {
    let _slot = process_slot(false);
    let (_dir, root) = fixture(true);
    let server = Server::outside_root();
    init(&server, &root);
    let output = server.command(&root)
        .env_remove("CODEGRAPH_DIR")
        .env("CODEGRAPH_ASCII", "1")
        .env("NO_COLOR", "1")
        .arg("index")
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "index: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Done"), "{stdout}");
    assert!(!stdout.contains("Your .gitignore excludes"), "{stdout}");
    assert!(!root.join("codegraph.json").exists());
}

#[test]
fn zit_quiet_index_prints_nothing_for_the_offer() {
    let _slot = process_slot(false);
    let (_dir, root) = fixture(false);
    let server = Server::outside_root();
    init(&server, &root);
    let output = server.command(&root)
        .env_remove("CODEGRAPH_DIR")
        .env("CODEGRAPH_ASCII", "1")
        .env("NO_COLOR", "1")
        .args(["index", "-q"])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "index: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(output.stdout, b"");
}

#[test]
fn zit_interactive_index_yes_writes_codegraph_json_and_reindexes() {
    let _slot = process_slot(false);
    let (_dir, root) = fixture(false);
    let server = Server::outside_root();
    init(&server, &root);
    let env = ::cli_support::ServeEnv {
        state_dir: Some(server.state.to_string_lossy().into_owned()),
        no_watchdog: Some("1".into()),
        ppid_poll: Some("0".into()),
        ..Default::default()
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = ::cli_index::index_maintenance_command(
        "index",
        &[root.to_string_lossy().into_owned()],
        &root,
        &env,
        &::cli_support::ASCII_GLYPHS,
        true,
        &mut Cursor::new("y\n"),
        &mut out,
        &mut err,
    );
    assert_eq!(status, 0, "index: {}", String::from_utf8_lossy(&err));
    let stdout = String::from_utf8(out).unwrap();
    for text in [
        "Index it now? Adds it to codegraph.json.".to_string(),
        format!("Added 1 entry to codegraph.json {} re-indexing…", ::cli_support::ASCII_GLYPHS.dash),
        "Indexed 1 files".to_string(),
        "Done".to_string(),
    ] {
        assert!(stdout.contains(&text), "missing {text:?} in {stdout:?}");
    }
    let config: serde_json::Value = serde_json::from_slice(&std::fs::read(root.join("codegraph.json")).unwrap()).unwrap();
    assert_eq!(config["includeIgnored"], serde_json::json!(["/child/"]));
}
