use serde_json::{json, Map};

use crate::shared::{EdgeKind, NodeKind, Provenance};
use crate::tools::handlers::test_graph::{edge, graph_project, symbol};

use super::format_trail::format_trail;

#[test]
fn callees_and_callers_are_named_with_their_places() {
    // The shape of golden node/dispatch-in-file.txt's trail.
    let mut nodes = vec![
        symbol("d", NodeKind::Function, "dispatch", "src/mod.rs", 31),
        symbol("m", NodeKind::Function, "main", "src/main.rs", 15),
    ];
    let mut edges = vec![
        edge("m", "d", EdgeKind::Calls),
        edge("d", "d", EdgeKind::Calls),
    ];
    for i in 0..13 {
        let id = format!("r{i:02}");
        nodes.push(symbol(
            &id,
            NodeKind::Function,
            "run",
            &format!("src/c{i:02}.rs"),
            3,
        ));
        edges.push(edge("d", &id, EdgeKind::Calls));
    }
    let project = graph_project("trail", &nodes, &edges);
    let text = format_trail(&project.open(), &nodes[0]);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[..2],
        [
            "",
            "**Trail — codegraph_node any of these to follow it (no Read needed)**"
        ]
    );
    assert!(
        lines[2].starts_with("**Calls →** run (src/c00.rs:3), run (src/c01.rs:3), "),
        "{text}"
    );
    assert!(lines[2].ends_with("run (src/c11.rs:3), +1 more"), "{text}");
    assert_eq!(lines[3], "**Called by ←** main (src/main.rs:15)");
}

#[test]
fn a_synthesized_hop_reads_as_dynamic_and_no_neighbours_is_no_trail() {
    let nodes = [
        symbol("a", NodeKind::Function, "emit", "src/a.rs", 3),
        symbol("b", NodeKind::Function, "onUpdate", "src/b.rs", 9),
    ];
    let mut metadata = Map::new();
    metadata.insert("synthesizedBy".into(), json!("callback"));
    metadata.insert("registeredAt".into(), json!("src/app.rs:12"));
    let mut hop = edge("a", "b", EdgeKind::Calls);
    hop.metadata = Some(metadata);
    hop.provenance = Some(Provenance::Heuristic);
    let project = graph_project("trail-dynamic", &nodes, &[hop]);
    let text = format_trail(&project.open(), &nodes[0]);
    let calls = text.lines().nth(2).unwrap();
    assert!(
        calls.starts_with("**Calls →** onUpdate (src/b.rs:9) [dynamic: "),
        "{text}"
    );
    assert!(calls.ends_with(" @src/app.rs:12]"), "{text}");
    let lone = graph_project("trail-none", &nodes, &[]);
    assert_eq!(format_trail(&lone.open(), &nodes[0]), "");
}
