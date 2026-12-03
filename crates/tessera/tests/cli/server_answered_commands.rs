//! `context`, `affected` and `grep` run as the built binary over an index `init` built, so the machine server
//! answers them (server spec rule 39): the CLI picks the index root (the nearest `.codegraph` folder at or above
//! its start, or `-p`), the server reads it, and what the command needs from its process (`affected --stdin`'s
//! text) travels with the request. With no initialized index, they and `checkpoint` print their not-initialized
//! lines.

use crate::process_slot::process_slot;
use crate::repo::Repo;
use crate::routed_tool_commands::Server;
use std::io::Write;
use std::path::Path;
use std::process::{Output, Stdio};

/// The fork's `cli-affected-paths` fixture (src/util.ts <- src/helper.ts <- src/helper.test.ts) with a `parseToken`
/// for `context` and `grep`.
const FILES: &[(&str, &str)] = &[
    ("src/util.ts", "export function util(x: number){ return x + 1; }\n"),
    ("src/helper.ts", "import { util } from './util';\nexport function helper(){ return util(1); }\n"),
    ("src/helper.test.ts", "import { helper } from './helper';\ntest('t', () => helper());\n"),
    ("src/auth.ts", "export function parseToken(t: string){ return t.trim().length; }\n"),
];

/// The binary with `args`, run from `cwd` through `server`, with `stdin` as its input.
fn run(server: &Server, cwd: &Path, args: &[&str], stdin: &str) -> Output {
    let mut child = server.command(cwd).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

fn text(output: &Output) -> (Option<i32>, String, String) {
    (output.status.code(), String::from_utf8_lossy(&output.stdout).into_owned(), String::from_utf8_lossy(&output.stderr).into_owned())
}

#[test]
fn zit_context_affected_and_grep_are_answered_by_the_server_from_the_index_the_cli_picks() {
    let _slot = process_slot(false);
    let fixture = Repo::new("server-answered-commands");
    let root = fixture.repo();
    for (path, source) in FILES {
        std::fs::write(root.join(path), source).unwrap();
    }
    let server = Server::new(fixture.dir.join("state"));
    let init = server.command(&root).args(["init", "-y"]).arg(&root).output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    let nested = root.join("src");
    let elsewhere = fixture.dir.clone();
    let root_arg = root.to_str().unwrap();

    let (code, out, err) = text(&run(&server, &elsewhere, &["context", "-p", root_arg, "--format", "json", "parseToken"], ""));
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");
    let context: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(context["query"], "parseToken");
    assert!(!context["nodes"].as_array().unwrap().is_empty(), "{context}");

    let affected = run(&server, &nested, &["affected", "--stdin", "--quiet"], "  ./src/util.ts  \n\n");
    assert_eq!(text(&affected), (Some(0), "src/helper.test.ts\n".to_string(), String::new()));
    let affected = run(&server, &elsewhere, &["affected", "src/util.ts", "-p", root_arg, "--quiet"], "");
    assert_eq!(text(&affected), (Some(0), "src/helper.test.ts\n".to_string(), String::new()));

    // From the root, then the same answer from a nested folder (the ancestor's index) and from `-p`/`--path`, which
    // resolves against the working directory with no upward walk.
    let (code, from_root, err) = text(&run(&server, &root, &["grep", "parseToken"], ""));
    assert_eq!((code, err.as_str()), (Some(0), ""), "{from_root}");
    assert!(from_root.contains("src/auth.ts:L1"), "{from_root}");
    let rows: [(&Path, &[&str]); 4] = [
        (&nested, &["grep", "parseToken"]),
        (&elsewhere, &["grep", "parseToken", "-p", root_arg]),
        (&elsewhere, &["grep", "parseToken", "--path", root_arg]),
        (&nested, &["grep", "parseToken", "-p", ".."]),
    ];
    for (cwd, args) in rows {
        assert_eq!(text(&run(&server, cwd, args, "")), (Some(0), from_root.clone(), String::new()), "{args:?}");
    }
}

/// From a folder with no initialized index at or above it, each command prints its not-initialized line and exits
/// 1, whether the CLI finds no `.codegraph` folder or the server finds the one it picked uninitialized.
#[test]
fn zit_without_an_initialized_index_each_command_says_so() {
    let _slot = process_slot(false);
    for index_file in [false, true] {
        let fixture = Repo::new(if index_file { "server-answered-uninitialized" } else { "server-answered-no-index" });
        let empty = fixture.dir.join("empty");
        std::fs::create_dir(&empty).unwrap();
        if index_file {
            // An index file, so the CLI asks the server, whose schema check finds no initialized index in it.
            std::fs::create_dir(empty.join(".codegraph")).unwrap();
            std::fs::write(empty.join(".codegraph/tessera.db"), "").unwrap();
        }
        said_uninitialized(&Server::new(fixture.dir.join("state")), &empty, index_file);
    }
}

/// Each command run from `empty` prints its not-initialized line and exits 1, with nothing on stdout.
fn said_uninitialized(server: &Server, empty: &Path, index_file: bool) {
    let not_initialized = format!("{} CodeGraph not initialized in {}\n", ::cli_support::UNICODE_GLYPHS.err, empty.display());
    let no_index = format!(
        "✗ no codegraph index at or above {} — run {} init in the project first\n",
        empty.display(),
        ::shared::PROGRAM_NAME
    );
    let rows: [(&[&str], &String); 5] = [
        (&["checkpoint"], &not_initialized),
        (&["context", "some", "task"], &not_initialized),
        // parseInt reads "3abc" as 3, so the command gets past its options to the index.
        (&["context", "--max-nodes", "3abc", "task"], &not_initialized),
        (&["affected", "src/a.ts"], &not_initialized),
        (&["grep", "TOKEN"], &no_index),
    ];
    for (args, expected) in rows {
        let case = format!("{args:?} index_file={index_file}");
        assert_eq!(text(&run(server, empty, args, "")), (Some(1), String::new(), expected.clone()), "{case}");
    }
}
