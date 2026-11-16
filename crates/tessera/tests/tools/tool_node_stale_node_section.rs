use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::source_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_node::handlers::node::stale_node_section;

#[test]
fn rit_a_small_file_is_served_whole_and_a_big_one_or_no_code_gets_the_notice() {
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
    let whole = stale_node_section(&project.open(), &node, true);
    assert!(
        whole.starts_with("**area** (function)\n\n**Location:** src/lib.rs:3 — ⚠ as of the last index sync; the file has changed on disk since, so this line may be shifted\n\n> ⚠ `src/lib.rs` changed on disk"),
        "{whole}"
    );
    assert!(
        whole.ends_with("\n\n```rust\n1\t// moved\n2\tfn area() {}\n```"),
        "{whole}"
    );
    let notice = stale_node_section(&project.open(), &node, false);
    assert!(notice.contains("so its body is omitted rather than risk showing a different symbol's code. For current content, call codegraph_node with `file: \"src/lib.rs\"`"), "{notice}");
    std::fs::write(project.root().join("src/lib.rs"), "x\n".repeat(301)).unwrap();
    let big = stale_node_section(&project.open(), &node, true);
    assert!(big.contains("so its body is omitted"), "{big}");
}
