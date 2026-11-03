use serde_json::{json, Map, Value};

use crate::server::protocol::ToolResult;
use crate::shared::NodeKind;
use crate::tools::handlers::test_graph::{graph_project, symbol};
use crate::tools::project::test_project::TestProject;

use super::handle_search::handle_search;

fn call(project: &TestProject, args: Value) -> ToolResult {
    let Value::Object(map) = args else {
        panic!("not an object")
    };
    handle_search(&project.open(), &map, None)
}

#[test]
fn hits_are_listed_and_no_hit_has_the_forks_sentence() {
    let nodes = [symbol("a", NodeKind::Function, "renderPage", "src/a.rs", 3)];
    let project = graph_project("search-answer", &nodes, &[]);
    let found = call(&project, json!({"query": "renderPage"}));
    assert_eq!(
        found.content[0].text,
        "**Search Results (1 found)**\n\n**renderPage** (function)\nsrc/a.rs:3\n"
    );
    let none = call(&project, json!({"query": "zzzqqq"}));
    assert_eq!(none.content[0].text, "No results found for \"zzzqqq\"");
}

#[test]
fn a_missing_query_is_refused() {
    let project = graph_project("search-refused", &[], &[]);
    let refused = handle_search(&project.open(), &Map::new(), None);
    assert!(refused.is_error);
    assert_eq!(
        refused.content[0].text,
        "Error: query must be a non-empty string"
    );
}
