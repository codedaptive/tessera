//! Answers without their own completeness report an interrupted index job. Module-path and imports rows live in
//! `tool-parse-check`'s `xiu_incomplete_index_answers.rs`; changed rows live in `tool-changed`'s `xiu_changed.rs`.

use serde_json::{json, Value};
use ::server_core::protocol::ToolResult;
use ::store::{location::database_path, Store};
use ::tool_explore::handlers::explore::handle_explore::handle_explore;
use ::tool_grep::handlers::grep::handle_grep::handle_grep;
use ::tool_nav::handlers::callees::handle_callees::handle_callees;
use ::tool_nav::handlers::files::handle_files::handle_files;
use ::tool_nav::handlers::search::handle_search::handle_search;
use ::tool_node::handlers::node::handle_node::handle_node;
use ::tool_status::handlers::status::handle_status::handle_status;
use ::tool_support::project::IndexedProject;

use crate::indexed_repo::IndexedRepo;

const DETAIL: &str = "the index's last build or sync did not finish";
const SOURCE: &str = "pub fn target() { let marker = 7; }\npub fn caller() { target(); }\n";

fn text_answer(project: &IndexedProject, name: &str, args: &Value) -> ToolResult {
    let args = args.as_object().unwrap();
    match name {
        "status" => handle_status(project, args, None),
        "files" => handle_files(project, args, None),
        "search" => handle_search(project, args, None),
        "grep" => handle_grep(project, args, None),
        "explore" => handle_explore(project, args, None),
        "node-symbol" | "node-file" => handle_node(project, args, None),
        "callees" => handle_callees(project, args, None),
        _ => unreachable!(),
    }
}

#[test]
fn zit_incomplete_index_text_answers() {
    let repo = IndexedRepo::new("incomplete-text", &[("src/lib.rs", SOURCE)]);
    let project = repo.project();
    let rows = [
        ("status", json!({})),
        ("files", json!({"format":"flat"})),
        ("search", json!({"query":"target"})),
        ("grep", json!({"pattern":"marker"})),
        ("explore", json!({"query":"target"})),
        ("node-symbol", json!({"symbol":"target"})),
        ("node-file", json!({"file":"src/lib.rs"})),
        ("callees", json!({"symbol":"caller"})),
        ("suspects", json!({})),
    ];
    let mut failures = Vec::new();
    for (incomplete, state) in [(false, "complete"), (true, "incomplete")] {
        if incomplete {
            Store::open_writer(&database_path(repo.root())).unwrap().begin_index_job(1000).unwrap();
        }
        for (name, args) in &rows {
            let result = if *name == "suspects" { repo.call("codegraph_suspects", args.clone()) } else { text_answer(&project, name, args) };
            let text = &result.content[0].text;
            let expected = format!("\n\nMay be missing edges: {DETAIL}\nIndex: no revision write 1");
            let ok = if incomplete { text.ends_with(&expected) } else {
                !text.contains("May be missing edges:") && !text.lines().any(|line| line == "Complete.")
                    && text.ends_with("\n\nIndex: no revision write 1")
            };
            if result.is_error || !ok {
                failures.push(format!("{name}/{state}: {text:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_incomplete_index_json_answers() {
    let repo = IndexedRepo::new("incomplete-json", &[("src/lib.rs", SOURCE)]);
    let rows = [
        ("symbol", "codegraph_symbol", json!({"symbol":"target"})),
        ("symbols-in", "codegraph_symbols_in", json!({"file":"src/lib.rs"})),
        ("suspects", "codegraph_suspects", json!({"format":"json"})),
        ("grep", "codegraph_grep", json!({"pattern":"marker", "json":true})),
    ];
    let mut failures = Vec::new();
    for (incomplete, state) in [(false, "complete"), (true, "incomplete")] {
        if incomplete {
            Store::open_writer(&database_path(repo.root())).unwrap().begin_index_job(1000).unwrap();
        }
        for (name, tool, args) in &rows {
            let result = repo.call(tool, args.clone());
            let text = &result.content[0].text;
            let parsed = serde_json::from_str::<Value>(text);
            let ok = parsed.as_ref().is_ok_and(|value| {
                let completeness = value.get("completeness");
                let index = value.get("indexState").is_some();
                if incomplete {
                    completeness == Some(&json!({"complete":false,"reasons":[{"kind":"incomplete-index","detail":"the index's last build or sync did not finish"}]}))
                        && text.find("\"completeness\"").zip(text.find("\"indexState\"")).is_some_and(|(a, b)| a < b) && index
                } else {
                    completeness.is_none() && index
                }
            });
            if result.is_error || !ok {
                failures.push(format!("{name}/{state}: {text:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
