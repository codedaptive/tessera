use serde_json::json;

use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_nav::handlers::callers::handle_callers::handle_callers;

#[test]
fn rit_answers_the_callers_of_the_symbol() {
    let nodes = [
        symbol("run", NodeKind::Function, "run", "src/cli.rs", 10),
        symbol("main", NodeKind::Function, "main", "src/main.rs", 3),
    ];
    let project = graph_project(
        "callers-handler",
        &nodes,
        &[edge("main", "run", EdgeKind::Calls)],
    );
    let args = json!({"symbol": "run"}).as_object().unwrap().clone();
    let result = handle_callers(&project.open(), &args, None);
    assert_eq!(
        result.content[0].text,
        "**Callers of run (1 found)**\n\n- main (function) - src/main.rs:3\n\nMay be missing edges: the index's last build or sync did not finish\nIndex: no revision write 0"
    );
}
