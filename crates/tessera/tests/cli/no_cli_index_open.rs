//! No CLI command opens the index in its own process: the machine server answers (server spec rule 39, MISSION
//! Done item 7).
//!
//! Each command runs under macOS `sandbox-exec` with a profile that denies reading the data of, and writing, any
//! file under the fixture's `.codegraph` folder; its metadata stays readable. The machine server is started
//! outside the sandbox first, so it reads the index as usual. A command that opens the index in the CLI process
//! (the database or a probe of its schema) fails to read it; a command the server answers prints index data, and
//! `changed` prints the paths the server accepted for re-read. The `status` answers, sandboxed and plain, are
//! checked first, before `changed` moves the index: to be byte-equal, to carry the fixture's project path (and, in
//! JSON, its `indexPath`), and against fixed text and JSON pins with only paths, sizes, times, versions and write
//! counts masked, the text's WAL size line dropped and the index revision set to the fixture's HEAD; the text kind
//! rows, which the pin collapses, are compared with `KIND_ROWS`.

use crate::masked_status_json::masked_status_json;
use crate::masked_status_text::masked_status_text;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::routed_tool_commands::{started, Server};
use std::path::Path;
use std::process::{Command, Output};

const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

/// The fixture holds `Repo`'s `src/app/a.ts` (one exported constant) and `src/a.rs`: two file nodes, five Rust
/// functions, one trait, one struct and the constant make 10 nodes, with 13 edges.
const STATUS_TEXT: &str = concat!(
    "\nCodeGraph Status\n\nProject: <path>\n\nIndex Statistics:\n",
    "  Files:     2\n  Nodes:     10\n  Edges:     13\n  DB Size:   <N> MB\n",
    "  Backend:   PersistenceKit (SQLite) — full WAL + search sidecar\n  Journal:   wal\n\n",
    "Nodes by Kind:\n  <kinds>\n\nFiles by Language:\n  rust            1\n  typescript      1\n\n",
    "[OK] Index is up to date\n\n",
    "Index: <head> write <N>\n",
);
/// The text's kind rows, largest count first and ties in name order; the TypeScript `const` is a `constant`.
const KIND_ROWS: &[&str] = &[
    "  function        5",
    "  file            2",
    "  constant        1",
    "  struct          1",
    "  trait           1",
];
/// Every per-language and per-kind object is in name order, as the store and `read_status_facts` sort them.
const STATUS_JSON: &str = concat!(
    r#"{"initialized":true,"version":"<version>","projectPath":"<path>","indexPath":"<path>","lastIndexed":"<ts>","#,
    r#""fileCount":2,"nodeCount":10,"edgeCount":13,"dbSizeBytes":"<N>","walSizeBytes":"<N>","#,
    r#""backend":"PersistenceKit (SQLite) — full WAL + search sidecar","journalMode":"wal","#,
    r#""nodesByKind":{"constant":1,"file":2,"function":5,"struct":1,"trait":1},"#,
    r#""languages":["rust","typescript"],"filesByLanguage":{"rust":1,"typescript":1},"#,
    r#""parsedFilesByLanguage":{"rust":1,"typescript":1},"unparsedLanguages":[],"#,
    r#""pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"#,
    r#""index":{"builtWithVersion":"<version>","builtWithExtractionVersion":"<extraction>","#,
    r#""currentExtractionVersion":"<extraction>","reindexRecommended":false,"frameworksChangedSinceIndex":null,"#,
    r#""state":"complete","pendingRefs":0,"filesNeedingReindex":0,"filesWithParseErrors":0},"#,
    r#""indexState":[{"folder":"<path>","revision":"<head>","writes":"<N>"}]}"#,
);

/// The first commit the test adds, to `src/a.rs` beside `Repo`'s `a.ts`: a call (`alpha` -> `beta`), a trait with
/// one implementation and a call cycle.
const FIRST: &str = "pub fn alpha() { beta(); }\npub fn beta() {}\npub trait Shape {}\npub struct Square;\n\
impl Shape for Square {}\npub fn ping() { pong(); }\npub fn pong() { ping(); }\n";
/// The second commit adds `gamma`, which calls `beta` and which nothing calls: blast's seed and orphans' finding.
const SECOND: &str = "pub fn gamma() { beta(); }\n";

/// Each command with its arguments and a token in stdout that only the server's answer has: for the reading
/// commands, one read from the fixture's index; for `changed`, its accepted-path list; for `parse-check`, its check
/// of the empty stdin, which reads no index rows. `checkpoint`'s token is `head=` followed by the fixture's HEAD,
/// added where the rows are checked.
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
    (&["affected", "src/a.rs"], "No test files reached"),
    (&["grep", "beta"], "src/a.rs:L2"),
    (&["orphans", "--base", "HEAD~1"], "gamma"),
    (&["symbol", "alpha", "--json"], "pub fn alpha()"),
    (&["symbols-in", "src/a.rs", "--json"], "alpha"),
    (&["parse-check", "src/a.rs", "--json"], "\"parses\":true"),
    (&["node", "alpha"], "pub fn alpha()"),
    (&["node", "-f", "src/a.rs", "--symbols-only", "--json"], "gamma"),
    (&["explore", "alpha"], "pub fn alpha()"),
    (&["suspects"], "No suspect call edges."),
    // Last: `changed` has the server re-read the file, so no row after it reads an index it moved.
    (&["changed", "src/a.rs", "--json"], "\"accepted\":[\"src/a.rs\"]"),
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

/// The binary with `args` and extra environment, run with the server's environment inside the sandbox.
fn sandboxed(server: &Server, root: &Path, profile: &str, args: &[&str], env: &[(&str, &str)]) -> Output {
    let plain = server.command(root);
    let mut command = Command::new(SANDBOX_EXEC);
    command.args(["-p", profile]).arg(plain.get_program()).args(args).current_dir(root);
    for (key, value) in plain.get_envs() {
        match value {
            Some(value) => command.env(key, value),
            None => command.env_remove(key),
        };
    }
    command.envs(env.iter().copied()).output().unwrap()
}

fn assert_project_path(path: &str, root: &Path, canonical: &Path) {
    assert!(path == root.to_str().unwrap() || path == canonical.to_str().unwrap(), "unexpected project path: {path}");
}

fn assert_text_status(text: &str, root: &Path, canonical: &Path, expected: &str) {
    let project = text.lines().find_map(|line| line.strip_prefix("Project: ")).unwrap();
    assert_project_path(project, root, canonical);
    let kinds: Vec<_> =
        text.split_once("Nodes by Kind:\n").unwrap().1.lines().take_while(|line| !line.is_empty()).collect();
    assert_eq!(kinds, KIND_ROWS);
    assert_eq!(masked_status_text(text), expected);
}

fn assert_json_status(text: &str, root: &Path, canonical: &Path, expected: &serde_json::Value) {
    let actual: serde_json::Value = serde_json::from_str(text).unwrap();
    let project = actual["projectPath"].as_str().unwrap();
    assert_project_path(project, root, canonical);
    assert_eq!(actual["indexPath"].as_str().unwrap(), Path::new(project).join(".codegraph").to_str().unwrap());
    let masked: serde_json::Value = serde_json::from_str(&masked_status_json(text)).unwrap();
    assert_eq!(&masked, expected);
    assert_eq!(masked.to_string(), expected.to_string());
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

    // Status first: the rows end with `changed`, which has the server re-read the file and moves the index.
    let expected_text = STATUS_TEXT.replace("<head>", &head);
    let mut expected_json: serde_json::Value = serde_json::from_str(STATUS_JSON).unwrap();
    expected_json["indexState"][0]["revision"] = head.clone().into();
    let canonical = std::fs::canonicalize(&root).unwrap();

    // Fix glyphs and colours; mask fields that vary between runs or with the build, and collapse kind rows for the pin.
    let env = [("CODEGRAPH_ASCII", "1"), ("NO_COLOR", "1")];
    for args in [&["status"][..], &["status", "-j"][..]] {
        let plain = server.command(&root).args(args).envs(env).output().unwrap();
        let confined = sandboxed(&server, &root, &profile, args, &env);
        assert_eq!(plain.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&plain.stderr));
        assert_eq!(confined.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&confined.stderr));
        assert_eq!(confined.stdout, plain.stdout, "{args:?}");
        for output in [&confined.stdout, &plain.stdout] {
            let text = std::str::from_utf8(output).unwrap();
            if args.len() == 1 {
                assert_text_status(text, &root, &canonical, &expected_text);
            } else {
                assert_json_status(text, &root, &canonical, &expected_json);
            }
        }
    }

    let mut failures = Vec::new();
    for (args, token) in ROWS {
        let output = sandboxed(&server, &root, &profile, args, &[]);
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
