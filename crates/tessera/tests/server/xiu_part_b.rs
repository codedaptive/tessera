//! Xiu's reference and reach commands agree with the registered MCP tools.
use crate::cli_server::{started, Server};
use crate::index_state_masked::masked_json;
use crate::process_slot::process_slot;
use serde_json::{json, Value};
use std::path::Path;

pub(super) fn fixture() -> ::shared::test_support::TempDir {
    let dir = ::shared::test_support::TempDir::new("server-xiu-b-c");
    let root = dir.path.as_path();
    ::shared::test_repo::git(root, &["init", "-q"]);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"xiu-example\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    std::fs::write(root.join("src/lib.rs"), concat!(
        "pub mod a;\n",
        "use crate::a::double;\n",
        "use std::collections::{HashMap, HashSet};\n",
        "pub fn caller() -> i32 { double(3) }\n",
        "fn owner() { helper(); }\n",
        "fn helper() {}\n",
        "pub fn bound(x: i32) -> i32 { let y = x; y }\n",
    )).unwrap();
    std::fs::write(root.join("src/a.rs"), "pub fn double(x: i32) -> i32 { x * 2 }\n").unwrap();
    ::shared::test_repo::git(root, &["add", "-A"]);
    ::shared::test_repo::git(root, &["commit", "-q", "-m", "base"]);
    let built = ::index::build_project_index(root, &::store::location::database_path(root),
        &::index::IndexOptions { threads: 1, ..Default::default() }, std::time::Duration::ZERO,
        &mut |_| {}, None).unwrap();
    assert!(built.success, "{built:?}");
    dir
}

pub(super) fn server(root: &Path) -> Server {
    let server = Server::outside_root();
    let output = started(&server, root, root, &["suspects", "-p", root.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    server
}

/// Returns (parsed JSON, text) of one Xiu command after checking the CLI JSON equals the MCP tool's (masked), the text
/// has no `Stale:` line, and the text ends with one `Index: <revision> write <writes>` line per JSON `indexState`
/// entry (`no revision` when the revision is null or empty; SPEC-codegraph-server rule 53).
pub(super) fn answers(server: &Server, root: &Path, tool: &str, args: Value, words: &[&str]) -> (Value, String) {
    let projects = ::tool_support::registry::index_root_fixture_tests::open_table();
    let call = ::tool_support::registry::index_root_fixture_tests::wire_call(root, root, args, &projects);
    let registry = ::cli::registry::tool_registry();
    let mcp = registry.get(tool).unwrap().call(&call).unwrap();
    assert!(!mcp.is_error, "{mcp:?}");
    let run = |json: bool| {
        let mut command = server.command(root);
        command.args(words).args(["-p", root.to_str().unwrap()]);
        if json { command.arg("--json"); }
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap()
    };
    let json = run(true);
    assert_eq!(masked_json(&json), masked_json(&mcp.content[0].text));
    let value: Value = serde_json::from_str(&json).unwrap();
    let text = run(false);
    let states = value["indexState"].as_array().unwrap();
    assert!(!states.is_empty());
    let expected: Vec<String> = states.iter().map(|state| {
        let revision = state["revision"].as_str().filter(|r| !r.is_empty()).unwrap_or("no revision");
        format!("Index: {revision} write {}", state["writes"].as_u64().unwrap())
    }).collect();
    assert!(text.lines().all(|line| !line.starts_with("Stale: ")));
    assert_eq!(text.lines().rev().take(states.len()).collect::<Vec<_>>(), expected.iter().rev().map(String::as_str).collect::<Vec<_>>());
    (value, text)
}

/// When `owed`, JSON completeness is `{"complete": true, "reasons": []}` and `Complete.` precedes the `Index:` lines.
/// When not owed, there is no `completeness` key and no completeness line.
pub(super) fn assert_completeness(value: &Value, text: &str, owed: bool) {
    if !owed {
        assert!(value.get("completeness").is_none());
        assert!(text.lines().all(|line| line != "Complete." && !line.starts_with("May be missing edges: ")));
        return;
    }
    // Free functions avoid `dynamic`; calls bind through `use` and same-file names, avoiding `unresolved` and `name-only`.
    // `not-indexed` does not yet count files discovery passed over (nodes_completeness.rs:23-25), though SPEC rule 46
    // does: `.toml` is no source-files extension, so Cargo.toml is one, and counting it would give
    // `May be missing edges: 1 file not in the index`.
    assert_eq!(value["completeness"], json!({"complete": true, "reasons": []}), "{value}");
    let count = value["indexState"].as_array().unwrap().len();
    assert_eq!(text.lines().rev().nth(count), Some("Complete."));
}

fn missed(value: &Value, text: &str, symbol: &str) {
    assert_completeness(value, text, false);
    assert_eq!(value["candidates"], json!([]));
    assert!(value["not_found"].as_str().unwrap().contains(symbol));
    assert_eq!(text.lines().next(), value["not_found"].as_str());
}

fn references(symbol: &str, found: bool) {
    let _slot = process_slot(false);
    let fixture = fixture();
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(&server, root, "codegraph_references", json!({"symbol": symbol}), &["references", symbol]);
    if !found {
        missed(&value, &text, symbol);
        return;
    }
    assert_eq!(value["id"], "src/a.rs::double");
    let places = value["places"].as_array().unwrap();
    assert!(places.iter().any(|p| p["file"] == "src/a.rs" && p["line"] == 1 && p["kind"] == "definition"), "{value}");
    assert!(places.iter().any(|p| p["file"] == "src/lib.rs" && p["line"] == 4 && p["kind"] == "use"), "{value}");
    let files = value["files"].as_array().unwrap();
    assert!(files.iter().any(|f| f["file"] == "src/a.rs"));
    assert!(files.iter().any(|f| f["file"] == "src/lib.rs"));
    assert_completeness(&value, &text, true);
    assert_eq!(text.lines().next(), Some("src/a.rs::double"));
    assert!(text.lines().any(|line| line == "Files:"));
}

fn reachable(symbol: &str, found: bool) {
    let _slot = process_slot(false);
    let fixture = fixture();
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(&server, root, "codegraph_reachable", json!({"symbol": symbol}), &["reachable", symbol]);
    if !found {
        missed(&value, &text, symbol);
        return;
    }
    assert_eq!(value["id"], "src/a.rs::double");
    assert_completeness(&value, &text, true);
    assert_eq!(value["reached"], true);
    assert!(value["by"].as_array().unwrap().iter().any(|entry| entry["id"] == "src/lib.rs::caller" && entry["kind"] == "call"), "{value}");
    assert_eq!(text.lines().next(), Some("src/a.rs::double"));
    assert_eq!(text.lines().nth(1), Some("reached: true"));
}

fn orphaned_by(symbol: &str, found: bool) {
    let _slot = process_slot(false);
    let fixture = fixture();
    let root = fixture.path.as_path();
    let server = server(root);
    let (value, text) = answers(&server, root, "codegraph_orphaned_by", json!({"symbols": [symbol]}), &["orphaned-by", symbol]);
    if !found {
        missed(&value, &text, symbol);
        assert!(value.get("orphaned").is_none());
        return;
    }
    assert_completeness(&value, &text, true);
    assert_eq!(value["ids"], json!(["src/lib.rs::owner"]));
    assert!(value["orphaned"].as_array().unwrap().iter().any(|item| item["id"] == "src/lib.rs::helper"), "{value}");
    assert_eq!(text.lines().next(), Some("Set:"));
    assert_eq!(text.lines().nth(1), Some("  src/lib.rs::owner"));
}

macro_rules! rows {
    ($runner:ident; $($name:ident: ($symbol:expr, $found:expr)),+ $(,)?) => {
        $(#[test] fn $name() { $runner($symbol, $found); })+
    };
}
rows!(references; zit_references_found: ("double", true), zit_references_missing: ("missing_xiu_symbol", false));
rows!(reachable; zit_reachable_found: ("double", true), zit_reachable_missing: ("missing_xiu_symbol", false));
rows!(orphaned_by; zit_orphaned_by_found: ("owner", true), zit_orphaned_by_missing: ("missing_xiu_symbol", false));
