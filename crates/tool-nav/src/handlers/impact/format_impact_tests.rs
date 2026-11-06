use crate::shared::NodeKind;
use crate::tools::handlers::test_graph::symbol;

use super::format_impact::format_impact;

#[test]
fn symbols_are_grouped_by_file_in_the_order_met() {
    let nodes = [
        symbol(
            "d",
            NodeKind::Function,
            "dispatch",
            "src/commands/mod.rs",
            31,
        ),
        symbol("m", NodeKind::Function, "main", "src/main.rs", 15),
        symbol("h", NodeKind::Function, "help", "src/commands/mod.rs", 90),
    ];
    assert_eq!(
        format_impact("dispatch", &nodes),
        "**Impact: \"dispatch\" affects 3 symbols**\n\n**src/commands/mod.rs:**\ndispatch:31, help:90\n\n**src/main.rs:**\nmain:15\n"
    );
}
