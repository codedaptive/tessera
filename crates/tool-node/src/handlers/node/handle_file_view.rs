//! `handle_file_view`: `codegraph_node`'s file mode, a file read like the Read tool.

use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::PROGRAM_NAME;
use ::graph::disk::path_within_root;
use ::graph::graph::reader::GraphReader;
use ::tool_support::handlers::tool_failure;
use ::tool_support::project::IndexedProject;
use ::tool_support::text::truncate_output;

use super::dependents_summary::dependents_summary;
use super::file_symbol_map::file_symbol_map;
use super::file_symbol_nodes::file_symbol_nodes;
use ::tool_support::handlers::node::is_config_language::is_config_language;
use super::numbered_file_text::numbered_file_text;
use super::resolve_indexed_file::{line_suffix, resolve_indexed_file};
use ::tool_support::folder::{is_outside_folder, outside_folder_text};
use super::test_file_label::test_file_label;

/// The fork's `handleFileView`: `file_arg` resolved to one indexed file (`resolve_indexed_file`; several or none
/// have the fork's answers, except that none, when the argument less its line suffix lies outside a partial folder
/// (`is_outside_folder`), gives `outside_folder_text`; an empty index tells to run `<PROGRAM_NAME> index`, where the fork names
/// `codegraph`), its symbols (no file, import or export nodes) and its dependents
/// (`dependents_summary`). `symbols_only` gives the symbol map; a configuration file gives its keys only (fork
/// #383); otherwise the current bytes from disk, numbered like Read (`numbered_file_text`) from `offset` (a
/// JavaScript number), else from a line suffix on the argument, for `limit` lines, else the suffix's range. A file that cannot be read gives its
/// symbol map. The symbol-map answers are cut to the answer limit; the source is bounded by its own budget. A
/// store read that failed is the fork's tool failure. Every header carries `test_file_label` after the path.
pub fn handle_file_view(
    project: &IndexedProject,
    file_arg: &str,
    offset: Option<f64>,
    limit: Option<usize>,
    symbols_only: bool,
) -> ToolResult {
    let files = match project.graph().store().all_files() {
        Ok(files) => files,
        Err(err) => return tool_failure(&err.to_string()),
    };
    if files.is_empty() {
        return ToolResult::text(format!(
            "No files indexed. Run `{PROGRAM_NAME} index` first."
        ));
    }
    let lookup = resolve_indexed_file(&files, file_arg);
    let Some(record) = lookup.file else {
        if lookup.candidates.len() > 1 {
            let mut lines = vec![
                format!(
                    "\"{}\" matches {} indexed files — pass a longer path:",
                    lookup.shown,
                    lookup.candidates.len()
                ),
                String::new(),
            ];
            lines.extend(
                lookup
                    .candidates
                    .iter()
                    .take(25)
                    .map(|f| format!("- {}", f.path)),
            );
            return ToolResult::text(lines.join("\n"));
        }
        let path = line_suffix(file_arg)
            .and_then(|(suffix, _, _)| file_arg.get(..file_arg.len() - suffix))
            .unwrap_or(file_arg);
        if is_outside_folder(project.root(), path) {
            return ToolResult::text(outside_folder_text(path));
        }
        return ToolResult::text(format!(
            "No indexed file matches \"{file_arg}\". Codegraph indexes source files; configs/docs it doesn't parse won't appear — Read those directly."
        ));
    };
    let (offset, limit) = (offset.or(lookup.start), limit.or(lookup.count));
    let path = record.path.as_str();
    let label = test_file_label(path);
    let nodes = file_symbol_nodes(project.graph(), path);
    let deps = dependents_summary(&project.graph().dependent_file_paths(path));
    if let Some(err) = project.graph().take_error() {
        return tool_failure(&err.to_string());
    }
    let count = nodes.len();
    let plural = if count == 1 { "" } else { "s" };
    let mapped = |head: String, heading: &str, footer: String| {
        let mut out = vec![head, String::new()];
        if !nodes.is_empty() {
            out.extend(file_symbol_map(heading, &nodes));
        }
        out.extend([String::new(), footer]);
        ToolResult::text(truncate_output(&out.join("\n")))
    };
    if symbols_only {
        let mut out = vec![
            format!("**{path}**{label} — {count} symbol{plural}, {deps}"),
            String::new(),
        ];
        if nodes.is_empty() {
            out.push("_No indexed symbols in this file._".to_string());
        } else {
            out.extend(file_symbol_map("**Symbols**", &nodes));
        }
        out.extend([
            String::new(),
            "> Drop `symbolsOnly` (or pass `offset`/`limit`) to read the source, like Read.".into(),
        ]);
        return ToolResult::text(truncate_output(&out.join("\n")));
    }
    if is_config_language(record.language) {
        return mapped(
            format!("**{path}**{label} — configuration/data file, {deps}"),
            "**Keys (values withheld for safety)**",
            "> Values may be secrets, so codegraph indexes keys only. Read the file directly if you need a value.".into(),
        );
    }
    let content = path_within_root(project.root(), path)
        .and_then(|abs| std::fs::read(abs).ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    let Some(content) = content else {
        return mapped(
            format!(
                "**{path}**{label} — could not read from disk (it may have moved since indexing). {deps}"
            ),
            "**Symbols**",
            format!("> Read `{path}` directly for its current content."),
        );
    };
    ToolResult::text(numbered_file_text(
        path, &content, count, &deps, offset, limit,
    ))
}
