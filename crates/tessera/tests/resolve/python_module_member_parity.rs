//! Python module-member edges from fork 4fdda779's resolvePythonModuleMember.

use ::shared::{EdgeKind, NodeKind};
use crate::support::e2e::Graph;

fn calls_at(graph: &Graph, source: &str, line: u32) -> Vec<(NodeKind, String, String, u32)> {
    graph.all_edges().iter()
        .filter(|edge| edge.kind == EdgeKind::Calls && edge.line == Some(line))
        .filter(|edge| graph.nodes().iter().any(|n| n.id == edge.source && n.file_path == "pkg/main.py" && n.name == source))
        .map(|edge| {
            let target = graph.nodes().iter().find(|n| n.id == edge.target).expect("edge target");
            (target.kind, target.file_path.clone(), target.qualified_name.clone(), target.start_line)
        })
        .collect()
}

// Fork import-resolver.ts:3649-3680, 3698-3800; fixture indexed with fork 4fdda779.
#[test]
fn zit_u3b_module_member_and_shadowed_parameter() {
    let graph = Graph::index_with_imports(&[
        ("pkg/__init__.py", ""),
        ("pkg/ledger.py", "def append(x):\n    return x\n"),
        ("pkg/other.py", "def append(x):\n    return x\n"),
        ("pkg/main.py", "from pkg import ledger\n\n\ndef run():\n    ledger.append(1)\n\n\ndef shadow(ledger):\n    ledger.append(2)\n"),
    ]);
    assert_eq!(calls_at(&graph, "run", 5), [(NodeKind::Function, "pkg/ledger.py".into(), "append".into(), 1)]);
    assert_eq!(calls_at(&graph, "shadow", 9), []);
}
