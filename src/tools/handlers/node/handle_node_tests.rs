use serde_json::{json, Map, Value};

use crate::server::protocol::ToolResult;
use crate::shared::{Node, NodeKind};
use crate::tools::handlers::test_graph::{source_project, symbol};
use crate::tools::project::test_project::TestProject;

use super::handle_node::handle_node;

const A: &str = "fn poll() {\n    1\n}\n";
const B: &str = "// b\nfn poll() {\n    2\n}\n";

fn project(label: &str) -> TestProject {
    let nodes = [
        Node {
            end_line: 3,
            ..symbol("a", NodeKind::Function, "poll", "src/a.rs", 1)
        },
        Node {
            end_line: 4,
            ..symbol("b", NodeKind::Function, "poll", "src/b.rs", 2)
        },
    ];
    source_project(label, &[("src/a.rs", A), ("src/b.rs", B)], &nodes, &[])
}

fn call(project: &TestProject, args: Value) -> ToolResult {
    let Value::Object(map) = args else {
        panic!("not an object")
    };
    handle_node(&project.open(), &map, None)
}

fn text(project: &TestProject, args: Value) -> String {
    let result = call(project, args);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

#[test]
fn a_pinned_definition_is_its_section() {
    // The query of golden node/dispatch-in-file.txt (`node dispatch -f <file>`), in the MCP form.
    let project = project("node-pinned");
    assert_eq!(
        text(&project, json!({"symbol": "poll", "file": "b.rs", "includeCode": true})),
        "**poll** (function)\n\n**Location:** src/b.rs:2\n\n```rust\n2\tfn poll() {\n3\t    2\n4\t}\n```"
    );
    assert_eq!(
        text(&project, json!({"symbol": "poll", "line": 1})),
        "**poll** (function)\n\n**Location:** src/a.rs:1"
    );
}

#[test]
fn an_ambiguous_name_lists_every_definition() {
    let project = project("node-ambiguous");
    let listed = text(&project, json!({"symbol": "poll"}));
    assert!(
        listed.starts_with("**2 definitions named \"poll\"**\n\nRe-query with `includeCode: true`"),
        "{listed}"
    );
}

#[test]
fn a_file_alone_reads_the_file_and_a_missing_symbol_is_not_found() {
    let project = project("node-file");
    let read = text(&project, json!({"file": "src/a.rs", "symbol": "  "}));
    assert!(read.starts_with("**src/a.rs** — 4 lines, 1 symbol · no other indexed file depends on it\n\n1\tfn poll() {"), "{read}");
    assert_eq!(
        text(&project, json!({"symbol": "zzzqqq"})),
        "Symbol \"zzzqqq\" not found in the codebase"
    );
    let refused = handle_node(&project.open(), &Map::new(), None);
    assert!(refused.is_error);
    assert_eq!(
        refused.content[0].text,
        "Error: symbol must be a non-empty string"
    );
}
