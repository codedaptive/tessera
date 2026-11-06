//! Symbol search through the project's search and generated-file APIs.

use super::super::support::NavArgs;
use super::{cut_query_results, print_query_json, print_query_text, query_limit, rank_query_results};
use crate::cli::Glyphs;
use crate::shared::NodeKind;
use crate::tools::graph::symbol_lookup::SymbolLookupHost;
use crate::tools::project::IndexedProject;
use crate::tools::search::query::parse_query;
use std::io::Write;

/// Searches, stably down-ranks generated files, cuts to the limit and prints the chosen format.
pub(crate) fn query_command(
    project: &IndexedProject,
    args: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let search = args.positionals.first().map_or("", String::as_str);
    let limit = query_limit(args);
    let kinds = match args
        .options
        .get("--kind")
        .filter(|kind| !kind.is_empty())
        .map(|kind| kind.parse::<NodeKind>())
    {
        Some(Ok(kind)) => Some(vec![kind]),
        // An empty kind slice means all kinds to tools, not an unknown kind.
        Some(Err(_)) if parse_query(search).kinds.is_empty() => None,
        _ => Some(Vec::new()),
    };
    let results = match kinds {
        Some(kinds) => project.search_nodes_js_limit(search, &kinds, limit + 1.0)?,
        None => Vec::new(),
    };
    let paths: Vec<String> = results.iter().map(|hit| hit.node.file_path.clone()).collect();
    let (results, truncated) = cut_query_results(
        rank_query_results(results, &*project.generated_file_predicate(&paths)),
        limit,
    );
    if args.options.contains_key("--json") {
        print_query_json(&results, truncated, limit, out, err)
    } else {
        print_query_text(search, &results, truncated, limit, glyphs, out)
    }
    .map(|()| 0)
    .map_err(|error| error.to_string())
}
