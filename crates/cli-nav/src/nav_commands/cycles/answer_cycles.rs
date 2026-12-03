//! The `cycles` answer over an opened index (fork 4fdda779 src/bin/codegraph.ts:3174-3192).

use super::super::support::NavArgs;
use super::{print_cycles_json, print_cycles_text};
use ::cli_support::Glyphs;
use ::graph::graph::queries::GraphQueryManager;
use ::tool_support::project::IndexedProject;
use std::io::Write;

/// Prints the project's import cycles as JSON (`--json`) or text, then returns 1 when there are any and 0 when
/// there are none, so the whole report is written before the status (the fork sets `process.exitCode`, 3192). A
/// store read error during the query is an `Err`, never an empty report: `StoreGraph` turns a failed read into a
/// neutral result and keeps the error for `take_error`.
pub(in crate::nav_commands) fn answer_cycles(
    project: &IndexedProject,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let cycles = GraphQueryManager::new(project.graph()).find_circular_dependencies();
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    if options.options.contains_key("--json") {
        print_cycles_json(&cycles, out)
    } else {
        print_cycles_text(&cycles, glyphs, out)
    }
    .map_err(|error| error.to_string())?;
    Ok(i32::from(!cycles.is_empty()))
}
