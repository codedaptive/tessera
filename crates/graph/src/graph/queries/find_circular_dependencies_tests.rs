//! `find_circular_dependencies`: graph.test.ts, plus a real cycle.

use crate::shared::{EdgeKind, Language, NodeKind};
use crate::tools::graph::queries::GraphQueryManager;
use crate::tools::graph::reader::InMemoryGraph;
use crate::tools::graph::test_support::{edge, file, graph_fixture, node};

#[test]
fn the_fixture_has_no_cycles() {
    let g = graph_fixture();
    assert!(GraphQueryManager::new(&g)
        .find_circular_dependencies()
        .is_empty());
}

#[test]
fn reports_a_cycle_from_the_repeated_file() {
    let ts = Language::Typescript;
    let f = |id: &str, path: &str| node(id, NodeKind::Function, id, id, path, ts, 1);
    let g = InMemoryGraph::new(
        vec![f("a", "a.ts"), f("b", "b.ts"), f("c", "c.ts")],
        vec![
            edge("a", "b", EdgeKind::Calls, None),
            edge("b", "c", EdgeKind::Calls, None),
            edge("c", "b", EdgeKind::Calls, None),
        ],
        vec![file("a.ts", ts), file("b.ts", ts), file("c.ts", ts)],
    );
    assert_eq!(
        GraphQueryManager::new(&g).find_circular_dependencies(),
        [vec!["b.ts".to_string(), "c.ts".to_string()]]
    );
}
