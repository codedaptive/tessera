//! One PARITY_BURNDOWN row, exactly: the date, the Tessera commit, `<tool> m/q` (different over compared) for the
//! seven C2 burn-down tools in order whatever order the tallies come in (a tool with no tally reads 0/0), then the K-28
//! count over every tool.
use crate::burndown_row::burndown_row;
use crate::tool_tally::ToolTally;

fn row(tool: &str, compared: usize, different: usize, k28: usize) -> ToolTally {
    ToolTally {
        tool: tool.into(),
        compared,
        equal: compared - different,
        different,
        known: 0,
        skipped: 1,
        k28,
    }
}

#[test]
fn burndown_row_writes_the_seven_tools_in_c2_order_with_the_k28_count() {
    let tallies = [
        row("callers", 3, 1, 1),
        row("explore", 4, 4, 0),
        row("node", 6, 2, 0),
        row("search", 4, 3, 2),
        row("status", 1, 0, 0),
        row("impact", 3, 3, 1),
    ];
    assert_eq!(
        burndown_row(&tallies, "2026-11-04", "7e5457a"),
        "| 2026-11-04 | 7e5457a | status 0/1 | files 0/0 | search 3/4 | callers 1/3 | callees 0/0 | impact 3/3 | node 2/6 | K-28 4 |\n"
    );
}
