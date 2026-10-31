use super::{resolve_pending, ResolutionOutcome};
use crate::resolve::context::MemoryContext;
use crate::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};
use crate::store::{Store, StoreBatch};
use crate::sync::git::fake_git::temp_dir;

fn function(id: &str, name: &str, file_path: &str) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: name.into(),
        file_path: file_path.into(),
        language: Language::Rust,
        start_line: 1,
        end_line: 3,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn call(from: &str, name: &str, line: u32) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line,
        column: 4,
        file_path: Some("a.rs".into()),
        language: Some(Language::Rust),
        candidates: None,
        row_id: None,
    }
}

#[test]
fn resolved_references_become_edges_and_the_rest_are_parked() {
    let dir = temp_dir("resolve-pending");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let nodes = vec![
        function("caller", "caller", "a.rs"),
        function("target", "target", "b.rs"),
    ];
    let refs: Vec<UnresolvedReference> = (0..5)
        .map(|i| call("caller", if i == 2 { "missing" } else { "target" }, 2 + i))
        .collect();
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            references: &refs,
            ..StoreBatch::default()
        })
        .unwrap();
    let mut ctx = MemoryContext::default();
    for node in nodes {
        ctx.add_node(node);
    }
    let mut seen = Vec::new();
    let outcome = resolve_pending(&store, &ctx, None, 2, &mut |n| seen.push(n)).unwrap();
    assert_eq!(
        outcome,
        ResolutionOutcome::Ran {
            references: 5,
            resolved: 4,
            unresolved: 1,
            edges: 4
        }
    );
    assert_eq!(seen, vec![2, 4, 5], "one report per batch of two");
    let out = store.edges_out("caller", &[EdgeKind::Calls]).unwrap();
    assert_eq!(out.len(), 4);
    assert!(out.iter().all(|e| e.target == "target"));
    let pending = store.pending_references_after(0, 100, None).unwrap();
    assert!(
        pending.iter().all(|r| r.reference_name != "missing"),
        "the failure is parked: {pending:?}"
    );
}

#[test]
fn a_second_run_counts_only_the_edges_the_store_wrote() {
    let dir = temp_dir("resolve-pending-twice");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let nodes = vec![
        function("caller", "caller", "a.rs"),
        function("target", "target", "b.rs"),
    ];
    let refs = vec![call("caller", "target", 2), call("caller", "target", 3)];
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            references: &refs,
            ..StoreBatch::default()
        })
        .unwrap();
    let mut ctx = MemoryContext::default();
    for node in nodes {
        ctx.add_node(node);
    }
    let first = resolve_pending(&store, &ctx, None, 10, &mut |_| {}).unwrap();
    assert_eq!(
        first,
        ResolutionOutcome::Ran {
            references: 2,
            resolved: 2,
            unresolved: 0,
            edges: 2
        }
    );
    let second = resolve_pending(&store, &ctx, None, 10, &mut |_| {}).unwrap();
    assert_eq!(
        second,
        ResolutionOutcome::Ran {
            references: 2,
            resolved: 2,
            unresolved: 0,
            edges: 0
        }
    );
    assert_eq!(store.edges_out("caller", &[EdgeKind::Calls]).unwrap().len(), 2);
}

#[test]
fn an_empty_store_runs_and_tries_nothing() {
    let dir = temp_dir("resolve-pending-empty");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let ctx = MemoryContext::default();
    let outcome = resolve_pending(&store, &ctx, None, 10, &mut |_| panic!("no batch to report")).unwrap();
    assert_eq!(
        outcome,
        ResolutionOutcome::Ran {
            references: 0,
            resolved: 0,
            unresolved: 0,
            edges: 0
        }
    );
}
