//! `affected_report`: the affected command's work once the changed files are known: the no-files notice, the
//! `--filter` compile, then the walk and the report (`codegraph.ts:3053-3145` at `4fdda779`).

use super::affected_filter_matcher::affected_filter_matcher;
use super::collect_affected_tests::collect_affected_tests;
use super::print_affected::print_affected;
use crate::nav_commands::support::{js_parse_int, warn_rebuild_in_progress, NavArgs};
use ::cli_support::Glyphs;
use ::graph::graph::queries::GraphQueryManager;
use ::server_core::projects::ProjectHandle;
use ::shared::is_test_path;
use ::tool_support::project::{with_indexed_project, IndexedProject};
use std::io::Write;
use std::sync::Arc;

const FAILURE: &str = "Affected analysis failed";

/// With no `changed` file, writes the info line (nothing under `--quiet`) and stops before `--filter` is read, as
/// the fork exits there. Otherwise compiles `--filter` before the project is opened (`open`, the server's open
/// project, never closed here), so a bad pattern fails fast, then writes the rebuild warning on `err` while another
/// process rebuilds the index, and prints the report. Errs with the whole diagnostic: `Invalid --filter pattern
/// "…": …` for a malformed glob, `Affected analysis failed: …` for a failure to write, open or query.
pub(super) fn affected_report(
    changed: &[String],
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
    open: &dyn Fn() -> Result<Arc<dyn ProjectHandle>, String>,
) -> Result<(), String> {
    let failure = |error: String| format!("{FAILURE}: {error}");
    if changed.is_empty() {
        if options.options.contains_key("--quiet") {
            return Ok(());
        }
        let c = &glyphs.colors;
        let info = c.paint(c.blue, glyphs.info);
        return writeln!(out, "{info} No files provided. Use file arguments or --stdin.")
            .map_err(|error| failure(error.to_string()));
    }
    // An empty `--filter` is no filter, as the fork's truthiness test reads it.
    let filter = match options.options.get("--filter").filter(|p| !p.is_empty()) {
        None => None,
        Some(pattern) => Some(
            affected_filter_matcher(pattern)
                .map_err(|error| format!("Invalid --filter pattern \"{pattern}\": {error}"))?,
        ),
    };
    let is_test = |path: &str| filter.as_ref().map_or_else(|| is_test_path(path), |matches| matches(path));
    let handle = open().map_err(failure)?;
    with_indexed_project(handle.as_ref(), |project| {
        warn_rebuild_in_progress(handle.root(), glyphs, err)?;
        report(project, changed, options, &is_test, glyphs, out)
    })
    .unwrap_or_else(|| Err(format!("the project at {} is not an indexed project", handle.root().display())))
    .map_err(failure)
}

/// Walks the dependents of `changed` to `--depth` (`parseInt` of it, `"5"` when absent or empty), fails on
/// the first store error the reads met and prints the report.
fn report(
    project: &IndexedProject,
    changed: &[String],
    options: &NavArgs,
    is_test: &dyn Fn(&str) -> bool,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<(), String> {
    let depth = options.options.get("--depth").filter(|d| !d.is_empty()).map_or("5", String::as_str);
    let queries = GraphQueryManager::new(project.graph());
    let (tests, traversed) =
        collect_affected_tests(changed, js_parse_int(depth), is_test, &mut |file| queries.get_file_dependents(file));
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    let json = options.options.contains_key("--json");
    let quiet = options.options.contains_key("--quiet");
    print_affected(changed, &tests, traversed, json, quiet, glyphs, out).map_err(|error| error.to_string())
}
