use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::source_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_node::handlers::node::stale_node_section;

#[test]
fn rit_a_changed_file_shows_no_source() {
    let node = symbol("a", NodeKind::Function, "area", "src/lib.rs", 3);
    let project = source_project(
        "stale-section",
        &[("src/lib.rs", "fn area() {}\n")],
        &[node.clone()],
        &[],
    );
    std::fs::write(
        project.root().join("src/lib.rs"),
        "// moved\nfn area() {}\n\n",
    )
    .unwrap();
    let expected = "**area** (function)\n\n**Location:** src/lib.rs:3 — ⚠ as of the last index sync; the file has changed on disk since, so this line may be shifted\n\n\
        > ⚠ `src/lib.rs` changed on disk since this index, so its source is left out and the file is listed as stale at the end. Read the file for its current content; the change is picked up on that project's next index sync.";
    assert_eq!(stale_node_section(&project.open(), &node), expected);
}
