//! `answer_implementations`: lookup to output on an open project (fork 4fdda779 src/bin/codegraph.ts:2923-2998).

use super::super::graph::{describe_symbol_node, format_symbol_not_found};
use super::super::support::NavArgs;
use super::{
    collect_implementations, implementations_depth, implementations_json, print_implementations_text,
    ImplementationsAnswer,
};
use ::cli_support::Glyphs;
use ::graph::graph::go_package::GoPackageReader;
use ::graph::graph::symbol_lookup::{group_definitions, lookup_symbol_nodes};
use ::graph::graph::type_hierarchy::{build_type_hierarchy, can_have_hierarchy};
use ::shared::Node;
use ::tool_support::folder::is_outside_folder;
use ::tool_support::handlers::symbols::file_miss_note_text;
use ::tool_support::project::IndexedProject;
use std::io::Write;
use std::path::Path;

/// Resolves the symbol to types, collects their subtypes and prints them. An unknown symbol or one that is not a
/// type is an info line and status 0 (fork 2924-2933); a store error is `Err`. A `--file` that matches none of the
/// types' files adds a note: the outside-folder one when the file lies outside a partial folder, else the no-match one.
pub(in crate::nav_commands) fn answer_implementations(
    project: &IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let c = &glyphs.colors;
    let info = c.paint(c.blue, glyphs.info);
    let symbol = options.positionals[0].as_str();
    let packages = GoPackageReader::new(root);
    let found = lookup_symbol_nodes(project, symbol, Some(&|path| packages.package_of(path))).nodes;
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    if found.is_empty() {
        let names = project
            .search_nodes(symbol, &[], 5)?
            .into_iter()
            .map(|hit| hit.node.name)
            .collect::<Vec<_>>();
        writeln!(out, "{info} {}", format_symbol_not_found(symbol, &names)).map_err(|error| error.to_string())?;
        return Ok(0);
    }
    let targets: Vec<Node> = found.iter().filter(|node| can_have_hierarchy(node)).cloned().collect();
    if targets.is_empty() {
        writeln!(
            out,
            "{info} \"{symbol}\" is {} — not a type something can implement or extend.",
            describe_symbol_node(&found[0])
        )
        .map_err(|error| error.to_string())?;
        return Ok(0);
    }
    let file = options.options.get("--file").map(String::as_str);
    let grouped = group_definitions(&targets, file);
    let depth = implementations_depth(options.options.get("--depth").map(String::as_str));
    let collected = collect_implementations(
        grouped.groups,
        depth,
        &mut |focus| build_type_hierarchy(project.graph(), focus, false),
        &mut |path| std::fs::read_to_string(root.join(path)).ok(),
    );
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    let answer = ImplementationsAnswer {
        symbol,
        depth,
        file,
        filtered_out: grouped.filtered_out,
        // Asked only on a miss, because `is_outside_folder` may run git.
        note: file
            .filter(|_| grouped.filtered_out)
            .map(|file| file_miss_note_text(symbol, file, is_outside_folder(root, file))),
        collected,
    };
    if options.options.contains_key("--json") {
        let text = serde_json::to_string_pretty(&implementations_json(&answer)).map_err(|error| error.to_string())?;
        writeln!(out, "{text}")
    } else {
        print_implementations_text(&answer, glyphs, out)
    }
    .map_err(|error| error.to_string())?;
    Ok(0)
}
