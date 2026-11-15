use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::source_project;
use ::tool_support::handlers::test_graph::symbol;

use super::render_definitions::render_definitions;

fn polls(count: usize) -> Vec<Node> {
    (0..count)
        .map(|i| Node {
            end_line: 1,
            ..symbol(
                &format!("p{i:02}"),
                NodeKind::Method,
                "poll",
                &format!("src/p{i:02}.rs"),
                1,
            )
        })
        .collect()
}

#[test]
fn without_code_every_definition_is_listed_by_place() {
    let nodes = polls(2);
    let project = source_project("definitions-list", &[], &nodes, &[]);
    assert_eq!(
        render_definitions(&project.open(), "poll", &nodes, false),
        "**2 definitions named \"poll\"**\n\nRe-query with `includeCode: true` to get every body in one call — no need to pick one first.\n\n\
         - `poll` (method) — src/p00.rs:1\n- `poll` (method) — src/p01.rs:1"
    );
}

#[test]
fn rit_with_code_up_to_sixteen_bodies_come_whole_and_the_rest_are_listed() {
    let nodes = polls(18);
    let sources: Vec<(String, &str)> = nodes
        .iter()
        .map(|n| (n.file_path.clone(), "fn poll() {}\n"))
        .collect();
    let borrowed: Vec<(&str, &str)> = sources.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    let project = source_project("definitions-code", &borrowed, &nodes, &[]);
    let text = render_definitions(&project.open(), "poll", &nodes, true);
    assert!(text.starts_with("**18 definitions named \"poll\"**\nReturning 16 in full; 2 more listed below — pick the one you need (no Read required).\n\n**poll** (method)"), "{text}");
    assert_eq!(text.matches("\n\n---\n\n").count(), 15);
    assert!(text.contains("```rust\n1\tfn poll() {}\n```"), "{text}");
    assert!(text.ends_with(
        "**Other definitions**\n- `poll` (method) — src/p16.rs:1\n- `poll` (method) — src/p17.rs:1\n\n\
         > Need one of these in full? Call codegraph_node again with `file` (e.g. `\"p16.rs\"`) or `line` — do NOT Read it."
    ), "{text}");
}
