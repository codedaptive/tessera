//! One burn-down row: matched over total for the Done-1 tools, then different/compared for the seven C2 tools in a
//! stable order, so successive runs are comparable, and the K-28 count over every tally.
use crate::tool_tally::ToolTally;

/// Scenario answers count toward Done 2, not Done 1, so they stay out of matched/total (S-111(2)).
const DONE_2_TOOL: &str = "scenarios";

pub fn burndown_row(tallies: &[ToolTally], date: &str, commit: &str) -> String {
    let (matched, total) = tallies.iter().filter(|t| t.tool != DONE_2_TOOL)
        .fold((0, 0), |(m, n), t| (m + t.equal + t.known, n + t.compared + t.skipped));
    let mut row = format!("| {date} | {commit} | matched {matched}/{total} |");
    for tool in ["status", "files", "search", "callers", "callees", "impact", "node"] {
        let (different, compared) = tallies.iter().find(|t| t.tool == tool)
            .map(|t| (t.different, t.compared)).unwrap_or((0, 0));
        row.push_str(&format!(" {tool} {different}/{compared} |"));
    }
    row.push_str(&format!(" K-28 {} |\n", tallies.iter().map(|t| t.k28).sum::<usize>()));
    row
}
