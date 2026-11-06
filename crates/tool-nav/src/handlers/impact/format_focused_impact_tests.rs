use super::format_focused_impact::format_focused_impact;
use crate::shared::NodeKind;
use crate::tools::handlers::test_graph::symbol;

#[test]
fn outside_only_and_empty_radii_keep_the_pinned_headings_and_file_groups() {
    let nodes = [
        symbol("a", NodeKind::Function, "a", "lib/a.rs", 1),
        symbol("b", NodeKind::Function, "b", "lib/a.rs", 2),
    ];
    assert_eq!(
        format_focused_impact("a", &nodes, Some(&[])),
        "**Impact: \"a\" affects 0 symbols**\n\n## Outside focus (2)\n\n**lib/a.rs:**\na:1, b:2\n"
    );
    assert_eq!(
        format_focused_impact("a", &[], None),
        "**Impact: \"a\" affects 0 symbols**\n"
    );
}
