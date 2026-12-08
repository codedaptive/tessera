//! No CLI command opens the index in its own process: the machine server answers (server spec rule 39, MISSION
//! Done item 7).
//!
//! Each command runs under macOS `sandbox-exec` with a profile that denies reading the data of, and writing, any
//! file under the fixture's `.codegraph` folder; its metadata stays readable. The machine server is started
//! outside the sandbox first, so it reads the index as usual. A command that opens the index in the CLI process
//! (the database or a probe of its schema) fails to read it; a command the server answers prints index data.

use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::routed_tool_commands::{started, Server};
use std::path::Path;
use std::process::{Command, Output};

const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

/// The fixture's first commit: a call (`alpha` -> `beta`), a trait with one implementation and a call cycle.
const FIRST: &str = "pub fn alpha() { beta(); }\npub fn beta() {}\npub trait Shape {}\npub struct Square;\n\
impl Shape for Square {}\npub fn ping() { pong(); }\npub fn pong() { ping(); }\n";
/// The second commit adds `gamma`, which calls `beta` and which nothing calls: blast's seed and orphans' finding.
const SECOND: &str = "pub fn gamma() { beta(); }\n";

/// Each command with its arguments and a token in stdout that only an answer read from the fixture's index has.
/// `checkpoint`'s token is `head=` followed by the fixture's HEAD, added where the rows are checked.
const ROWS: &[(&[&str], &str)] = &[
    (&["query", "alpha"], "src/a.rs:1"),
    (&["callers", "beta"], "gamma"),
    (&["callees", "alpha"], "beta"),
    (&["impact", "beta"], "gamma"),
    (&["files"], "a.rs"),
    (&["blast", "--base", "HEAD~1"], "gamma"),
    (&["checkpoint"], "head="),
    (&["implementations", "Shape"], "Square"),
    (&["cycles"], "No circular imports found"),
    (&["context", "alpha"], "pub fn alpha()"),
    (&["affected", "src/a.rs"], "No test files affected"),
    (&["grep", "beta"], "src/a.rs:L2"),
    (&["orphans", "--base", "HEAD~1"], "gamma"),
    (&["symbol", "alpha", "--json"], "pub fn alpha()"),
    (&["symbols-in", "src/a.rs", "--json"], "alpha"),
    (&["node", "alpha"], "pub fn alpha()"),
    (&["node", "-f", "src/a.rs", "--symbols-only", "--json"], "gamma"),
    (&["explore", "alpha"], "pub fn alpha()"),
    (&["suspects"], "No suspect call edges."),
    (&["status"], "Nodes by Kind:"),
    (&["status", "-j"], "\"initialized\":true"),
];

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn commit(root: &Path, source: &str, message: &str) {
    std::fs::write(root.join("src/a.rs"), source).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", message]);
}

/// Denies reading the data of, and writing, every file under `root/.codegraph`, except its `.gitignore`, which git
/// reads for a status and which is no part of the index.
fn profile(root: &Path) -> String {
    let index = root.join(".codegraph");
    format!(
        "(version 1)(allow default)(deny file-read-data file-write* (subpath \"{}\"))\
         (allow file-read-data (literal \"{}\"))",
        index.display(),
        index.join(".gitignore").display()
    )
}

/// The binary with `args`, run as the server's `command` would run it (its environment), inside the sandbox.
fn sandboxed(server: &Server, root: &Path, profile: &str, args: &[&str]) -> Output {
    let plain = server.command(root);
    let mut command = Command::new(SANDBOX_EXEC);
    command.args(["-p", profile]).arg(plain.get_program()).args(args).current_dir(root);
    for (key, value) in plain.get_envs() {
        match value {
            Some(value) => command.env(key, value),
            None => command.env_remove(key),
        };
    }
    command.output().unwrap()
}

/// Every command answers from a CLI process that cannot read the index, so none opens it itself.
#[test]
fn zit_no_cli_command_opens_the_index_the_server_answers() {
    let _slot = process_slot(false);
    let fixture = Repo::new("no-cli-index-open");
    let root = fixture.repo();
    std::fs::create_dir_all(root.join("src")).unwrap();
    commit(&root, FIRST, "first");
    commit(&root, &format!("{FIRST}{SECOND}"), "second");
    let head = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let server = Server::new(fixture.dir.join("state"));

    let init = server.command(&root).args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    // Started outside the sandbox, the server reads the index; the sandboxed commands below only reach it.
    let warm = started(&server, &root, &root, &["explore", "alpha"]);
    assert_eq!(warm.status.code(), Some(0), "explore: {}", String::from_utf8_lossy(&warm.stderr));

    // The profile must deny the index's data, or a passing row would prove nothing.
    let profile = profile(&root);
    let mut cat = Command::new(SANDBOX_EXEC);
    let cat = cat.args(["-p", &profile, "/bin/cat"]).arg(root.join(".codegraph/tessera.db")).output().unwrap();
    assert!(!cat.status.success(), "the sandbox let the index be read");
    assert!(String::from_utf8_lossy(&cat.stderr).contains("Operation not permitted"), "{cat:?}");

    let mut failures = Vec::new();
    for (args, token) in ROWS {
        let output = sandboxed(&server, &root, &profile, args);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let token = if args[0] == "checkpoint" { format!("{token}{head}") } else { token.to_string() };
        // checkpoint exits 3 when the index is behind the tree; 1 is a failure.
        let code_ok = match args[0] {
            "checkpoint" => matches!(output.status.code(), Some(0 | 3)),
            _ => output.status.code() == Some(0),
        };
        if !code_ok || !stdout.contains(&token) {
            failures.push(format!(
                "{}: exit {:?}, stdout has {token:?}: {}; stderr: {}",
                args.join(" "),
                output.status.code(),
                stdout.contains(&token),
                String::from_utf8_lossy(&output.stderr).trim_end()
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} commands did not answer without reading the index:\n{}",
        failures.len(),
        ROWS.len(),
        failures.join("\n")
    );

    for args in [&["status"][..], &["status", "-j"][..]] {
        let plain = server.command(&root).args(args).output().unwrap();
        let confined = sandboxed(&server, &root, &profile, args);
        assert_eq!(plain.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&plain.stderr));
        assert_eq!(confined.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&confined.stderr));
        assert_eq!(confined.stdout, plain.stdout, "{args:?}");
    }

    let empty = fixture.dir.join("empty");
    std::fs::create_dir(&empty).unwrap();
    for (args, token) in [(&["status"][..], "Not initialized"), (&["status", "-j"][..], "\"initialized\":false")] {
        let output = server.command(&empty).args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains(token), "{args:?}: {stdout}");
        if args.len() == 1 {
            assert!(stdout.contains(empty.to_str().unwrap()), "{args:?}: {stdout}");
        }
    }
}
