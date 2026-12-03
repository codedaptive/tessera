use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::source_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_node::handlers::node::render_node_section;

const LIB: &str = "pub struct Circle {}\nimpl Circle {\n    pub fn area(&self) -> f64 {\n        helper()\n    }\n}\nfn helper() -> f64 { 1.0 }\n";

fn nodes() -> Vec<Node> {
    vec![
        symbol("c", NodeKind::Struct, "Circle", "src/lib.rs", 1),
        Node {
            end_line: 5,
            ..symbol("a", NodeKind::Method, "area", "src/lib.rs", 3)
        },
        Node {
            end_line: 7,
            ..symbol("h", NodeKind::Function, "helper", "src/lib.rs", 7)
        },
    ]
}

#[test]
fn rit_a_leaf_shows_its_numbered_source_and_its_trail() {
    let nodes = nodes();
    let edges = [
        edge("c", "a", EdgeKind::Contains),
        edge("a", "h", EdgeKind::Calls),
    ];
    let project = source_project("section-leaf", &[("src/lib.rs", LIB)], &nodes, &edges);
    let text = render_node_section(&project.open(), &nodes[1], true);
    assert_eq!(
        text,
        "**area** (method)\n\n**Location:** src/lib.rs:3\n\n```rust\n3\t    pub fn area(&self) -> f64 {\n4\t        helper()\n5\t    }\n```\n\
         **Trail — codegraph_node any of these to follow it (no Read needed)**\n**Calls →** helper (src/lib.rs:7)"
    );
    let bare = render_node_section(&project.open(), &nodes[2], false);
    assert_eq!(
        bare,
        "**helper** (function)\n\n**Location:** src/lib.rs:7\n\
         **Trail — codegraph_node any of these to follow it (no Read needed)**\n**Called by ←** area (src/lib.rs:3)"
    );
}

#[test]
fn rit_a_container_shows_its_members() {
    let nodes = nodes();
    let edges = [edge("c", "a", EdgeKind::Contains)];
    let project = source_project("section-container", &[("src/lib.rs", LIB)], &nodes, &edges);
    let text = render_node_section(&project.open(), &nodes[0], true);
    assert!(
        text.contains("\n\n**Members (1):**\n\n- area (method):3\n\n> Structural outline only."),
        "{text}"
    );
}

#[test]
fn rit_a_changed_file_is_never_sliced() {
    let nodes = nodes();
    let project = source_project("section-stale", &[("src/lib.rs", LIB)], &nodes, &[]);
    std::fs::write(
        project.root().join("src/lib.rs"),
        "fn helper() -> f64 { 1.0 }\n",
    )
    .unwrap();
    let text = render_node_section(&project.open(), &nodes[1], true);
    assert!(text.contains("— ⚠ as of the last index sync;"), "{text}");
    assert!(!text.contains("```"), "{text}");
    assert!(
        text.ends_with("> ⚠ `src/lib.rs` changed on disk since this index, so its source is left out and the file is listed as stale at the end. Read the file for its current content; the change is picked up on that project's next index sync."),
        "{text}"
    );
}
