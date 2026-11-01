use super::{neighbour_answer, NeighbourSide};
use crate::shared::{EdgeKind, Node, NodeKind};
use crate::tools::handlers::test_graph::{edge, graph_project, symbol};
use serde_json::{json, Value};

fn answer(nodes: &[Node], edges: &[crate::shared::Edge], args: Value) -> String {
    let project = graph_project("neighbour-focus", nodes, edges);
    let result = neighbour_answer(
        &project.open(),
        args.as_object().unwrap(),
        NeighbourSide::Callers,
    );
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

#[test]
fn nav_rework_inside_and_outside_are_capped_independently_with_relationship_labels() {
    let nodes = [
        symbol("target", NodeKind::Function, "target", "src/target.rs", 1),
        symbol("a", NodeKind::Function, "a", "src/a.rs", 2),
        symbol("b", NodeKind::Function, "b", "src/b.rs", 3),
        symbol("c", NodeKind::Function, "c", "srcx/c.rs", 4),
        symbol("d", NodeKind::Function, "d", "srcx/d.rs", 5),
    ];
    let edges = [
        edge("a", "target", EdgeKind::Calls),
        edge("b", "target", EdgeKind::Calls),
        edge("c", "target", EdgeKind::Imports),
        edge("d", "target", EdgeKind::Imports),
    ];
    let text = answer(
        &nodes,
        &edges,
        json!({"symbol":"target", "limit":1.5, "__cgSessionFocus":["src"]}),
    );
    assert_eq!(text, "**Callers of target (1 found)**\n\n- a (function) - src/a.rs:2\n\n> Showing 1.5 of 2 callers; pass `limit` (up to 100) to widen.\n\n## Outside focus (2)\n\n- c (function) - srcx/c.rs:4 — via import\n- … +0.5 more (pass `limit` to widen)");
}

#[test]
fn nav_rework_grouped_definitions_keep_empty_inside_wording_and_file_filter_notes() {
    let nodes = [
        symbol("one", NodeKind::Function, "target", "src/a.rs", 1),
        symbol("two", NodeKind::Function, "target", "lib/b.rs", 2),
        symbol("caller", NodeKind::Function, "caller", "lib/c.rs", 3),
    ];
    let edges = [edge("caller", "one", EdgeKind::Calls)];
    let all = answer(
        &nodes,
        &edges,
        json!({"symbol":"target", "__cgSessionFocus":["src"]}),
    );
    assert!(
        all.contains("- (no callers inside the focus)\n\n## Outside focus (1)"),
        "{all}"
    );
    assert!(
        all.contains("**target** (function) — lib/b.rs:2\n- (no callers)"),
        "{all}"
    );
    let narrowed = answer(
        &nodes,
        &edges,
        json!({"symbol":"target", "file":"src/a.rs", "__cgSessionFocus":["src"]}),
    );
    assert!(
        narrowed.starts_with("**Callers of target (0 found)**"),
        "{narrowed}"
    );
    assert!(
        narrowed.contains("## Outside focus (1)") && !narrowed.contains("Aggregated results"),
        "{narrowed}"
    );
    let bad_file = answer(
        &nodes,
        &edges,
        json!({"symbol":"target", "file":"missing.rs", "__cgSessionFocus":["src"]}),
    );
    assert!(bad_file.contains("## Outside focus (1)"));
    assert!(bad_file.ends_with("no definition of \"target\" matches file \"missing.rs\" — showing all definitions instead."), "{bad_file}");
}

#[test]
fn fractional_callee_notices_keep_the_number_without_applying_focus() {
    let nodes = [
        symbol("a", NodeKind::Function, "a", "lib/a.rs", 1),
        symbol("b", NodeKind::Function, "b", "lib/b.rs", 2),
        symbol("c", NodeKind::Function, "c", "lib/c.rs", 3),
    ];
    let edges = [
        edge("a", "b", EdgeKind::Calls),
        edge("a", "c", EdgeKind::Calls),
    ];
    let project = graph_project("callee-fraction", &nodes, &edges);
    let args = json!({"symbol":"a", "limit":1.5, "__cgSessionFocus":["src"]});
    let result = neighbour_answer(
        &project.open(),
        args.as_object().unwrap(),
        NeighbourSide::Callees,
    );
    assert!(!result.is_error);
    assert!(
        result.content[0]
            .text
            .ends_with("\n\n> Showing 1.5 of 2 callees; pass `limit` (up to 100) to widen."),
        "{}",
        result.content[0].text
    );
    assert!(!result.content[0].text.contains("Outside focus"));
}
