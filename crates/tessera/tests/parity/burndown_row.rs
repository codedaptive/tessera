//! A stable order of the seven C2 burn-down tools makes successive burn-down runs comparable.
use crate::tool_tally::ToolTally;

pub fn burndown_row(tallies: &[ToolTally], date: &str, commit: &str) -> String {
    let mut row = format!("| {date} | {commit} |");
    for tool in ["status", "files", "search", "callers", "callees", "impact", "node"] {
        let (different, compared) = tallies.iter().find(|t| t.tool == tool)
            .map(|t| (t.different, t.compared)).unwrap_or((0, 0));
        row.push_str(&format!(" {tool} {different}/{compared} |"));
    }
    row.push_str(&format!(" K-28 {} |\n", tallies.iter().map(|t| t.k28).sum::<usize>()));
    row
}
