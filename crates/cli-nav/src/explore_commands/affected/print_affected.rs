//! `print_affected`: the affected command's report on stdout (`codegraph.ts:3119-3137` at `4fdda779`).

use ::cli_support::Glyphs;
use serde::Serialize;
use std::io::{self, Write};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AffectedReport<'a> {
    changed_files: &'a [String],
    affected_tests: &'a [String],
    total_dependents_traversed: usize,
}

/// Writes `tests` for `changed`: with `json`, the pretty JSON object `{changedFiles, affectedTests,
/// totalDependentsTraversed}` (it wins over `quiet`); with `quiet`, one path per line; otherwise an info line
/// when there are none, else a bold count heading, each path indented in cyan, and a blank line.
pub(super) fn print_affected(
    changed: &[String],
    tests: &[String],
    traversed: usize,
    json: bool,
    quiet: bool,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let c = &glyphs.colors;
    if json {
        let report = AffectedReport {
            changed_files: changed,
            affected_tests: tests,
            total_dependents_traversed: traversed,
        };
        serde_json::to_writer_pretty(&mut *out, &report)?;
        return writeln!(out);
    }
    if quiet {
        return tests.iter().try_for_each(|test| writeln!(out, "{test}"));
    }
    if tests.is_empty() {
        let info = c.paint(c.blue, glyphs.info);
        return writeln!(out, "{info} No test files affected by the changed files.");
    }
    let heading = format!("\nAffected test files ({}):\n", tests.len());
    writeln!(out, "{}", c.paint(c.bold, &heading))?;
    for test in tests {
        writeln!(out, "  {}", c.paint(c.cyan, test))?;
    }
    writeln!(out)
}
