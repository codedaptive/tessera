//! Graph command lookup and rendering through the public tools APIs.

use super::super::support::{js_parse_int, NavArgs};
use super::{
    collect_graph_definitions, format_symbol_not_found, graph_json, impact_depth, print_graph_json,
    print_graph_text, unlinked_callers_text, GraphAnswer,
};
use ::cli_support::Glyphs;
use ::graph::graph::go_package::GoPackageReader;
use ::graph::graph::symbol_lookup::group_definitions;
use ::graph::graph::symbol_lookup::lookup_symbol_nodes;
use ::tool_support::folder::{is_outside_folder, outside_folder_text};
use ::tool_support::project::IndexedProject;
use std::{io::Write, path::Path};

/// Resolves the symbol once; misses paint only the info glyph
/// (`codegraph.ts:366-367,2770` at `4fdda779`), and store errors are fatal. The `callers` text answer ends with
/// the unlinked-callers note (`unlinked_callers_text`) when some definition has no callers and failed references
/// carry the definitions' name. A `--file` hint that matched no definition gives the note `file_note` words.
pub(crate) fn graph_command(
    command: &str,
    project: &IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let c = &glyphs.colors;
    let symbol = options.positionals[0].as_str();
    let packages = GoPackageReader::new(root);
    let targets =
        lookup_symbol_nodes(project, symbol, Some(&|path| packages.package_of(path))).nodes;
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    if targets.is_empty() {
        let names = project
            .search_nodes(symbol, &[], 5)?
            .into_iter()
            .map(|hit| hit.node.name)
            .collect::<Vec<_>>();
        writeln!(
            out,
            "{} {}",
            c.paint(c.blue, glyphs.info),
            format_symbol_not_found(symbol, &names)
        )
        .map_err(|error| error.to_string())?;
        return Ok(0);
    }
    let file = options.options.get("--file").map(String::as_str);
    let grouped = group_definitions(&targets, file);
    let number = if command == "impact" {
        impact_depth(options.options.get("--depth").map(String::as_str))
    } else {
        // The fork defaults callers and callees to 20 results when no limit is supplied.
        js_parse_int(
            options
                .options
                .get("--limit")
                .map(String::as_str)
                .filter(|value| !value.is_empty())
                .unwrap_or("20"),
        )
    };
    let (collected, union) = collect_graph_definitions(project, grouped.groups, command, number);
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    let answer = GraphAnswer {
        command, symbol, file, filtered_out: grouped.filtered_out,
        note: file.filter(|_| grouped.filtered_out).map(|file| file_note(root, symbol, file)),
        collected, union, number,
    };
    if options.options.contains_key("--json") {
        print_graph_json(&graph_json(&answer), out).map_err(|error| error.to_string())?;
        return Ok(0);
    }
    // Read before printing, so a failed read fails the command with nothing half printed.
    let unlinked = unlinked_callers_text(project, command, &targets, &answer.collected)?;
    print_graph_text(&answer, glyphs, out).map_err(|error| error.to_string())?;
    if !unlinked.is_empty() {
        write!(out, "\n{unlinked}\n").map_err(|error| error.to_string())?;
    }
    Ok(0)
}

/// The note for a `--file` hint that matched no definition, as MCP's `file_filter_note` words it without its markdown
/// framing: `outside_folder_text` when the hint lies outside the partial folder at `root`, since "no definition
/// matches" would read as if the file held none. Asked only on a miss, because `is_outside_folder` may run git.
fn file_note(root: &Path, symbol: &str, file: &str) -> String {
    if is_outside_folder(root, file) {
        return format!(
            "{} Showing all definitions of \"{symbol}\" instead.",
            outside_folder_text(file)
        );
    }
    format!(
        "no definition of \"{symbol}\" matches file \"{file}\" — showing all definitions instead."
    )
}
