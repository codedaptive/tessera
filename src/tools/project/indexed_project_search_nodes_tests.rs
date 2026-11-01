use crate::shared::{Language, Node, NodeKind};

use super::test_project::{file_record, node, TestProject};

fn named(id: &str, kind: NodeKind, name: &str) -> Node {
    Node {
        name: name.into(),
        qualified_name: name.into(),
        ..node(id, kind, "src/a.rs", Language::Rust)
    }
}

fn rows() -> Vec<Node> {
    vec![
        named("a", NodeKind::Function, "signInWithGoogle"),
        named("b", NodeKind::Method, "signIn"),
        Node {
            docstring: Some("draws the widget".into()),
            ..named("c", NodeKind::Function, "render")
        },
    ]
}

fn ids(project: &TestProject, query: &str, kinds: &[NodeKind]) -> Vec<String> {
    let hits = project.open().search_nodes(query, kinds, 10).unwrap();
    hits.into_iter().map(|hit| hit.node.id).collect()
}

#[test]
fn the_search_ranks_the_exact_name_first_and_filters_by_kind() {
    let files = [file_record("src/a.rs", Language::Rust, 3)];
    let project = TestProject::with_rows("search-nodes", &rows(), &[], &files, true);
    assert_eq!(ids(&project, "signIn", &[]), ["b", "a"]);
    assert_eq!(ids(&project, "signIn", &[NodeKind::Function]), ["a"]);
    // The sidecar's full text reaches docstrings.
    assert_eq!(ids(&project, "widget", &[]), ["c"]);
}

#[test]
fn without_a_readable_sidecar_the_search_still_answers_by_name() {
    let files = [file_record("src/a.rs", Language::Rust, 3)];
    let project = TestProject::with_rows("search-nodes-bad", &rows(), &[], &files, false);
    std::fs::write(
        project.root().join(".codegraph/tessera-search.db"),
        b"not sqlite",
    )
    .unwrap();
    assert_eq!(ids(&project, "signIn", &[]), ["b", "a"]);
    assert!(ids(&project, "widget", &[]).is_empty());
}
