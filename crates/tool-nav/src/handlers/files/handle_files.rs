//! `handle_files`: answer `codegraph_files`.

use serde_json::{Map, Value};

use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::FileRecord;
use ::shared::PROGRAM_NAME;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::folder::{is_outside_folder, outside_folder_text};
use ::tool_support::handlers::tool_failure::tool_failure;
use ::tool_support::project::IndexedProject;
use ::tool_support::text::truncate_output;

use super::files_format::FilesFormat;
use super::format_files_flat::format_files_flat;
use super::format_files_grouped::format_files_grouped;
use super::format_files_tree::format_files_tree;
use super::glob_matches::glob_matches;
use super::normalize_path_filter::normalize_path_filter;
use super::read_files_args::read_files_args;

/// The fork's `handleFiles`: every file record of `project` (by path), kept when it is the `path` filter's
/// directory or below it (`normalize_path_filter`) and matches the `pattern` glob (`glob_matches`), laid out in the
/// call's format and cut to the answer limit (`truncate_output`). No file indexed, and no file left after the
/// filters, have the fork's own answers, except that no file left under a `path` filter outside a partial folder
/// (`is_outside_folder`) gives `outside_folder_text` for the path as given. A failed store read is the fork's tool failure. The worktree notice of a
/// borrowed index is the caller's to add (`_mismatch` is unread).
pub fn handle_files(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let args = read_files_args(args);
    let all = match project.graph().store().all_files() {
        Ok(all) => all,
        Err(err) => return tool_failure(&err.to_string()),
    };
    if all.is_empty() {
        return ToolResult::text(format!(
            "No files indexed. Run `{PROGRAM_NAME} index` first."
        ));
    }
    let filter = args
        .path
        .as_deref()
        .map(normalize_path_filter)
        .unwrap_or_default();
    let under = |f: &FileRecord| {
        filter.is_empty()
            || f.path == filter
            || f.path
                .strip_prefix(filter.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    };
    let files: Vec<&FileRecord> = all
        .iter()
        .filter(|f| under(f))
        .filter(|f| {
            args.pattern
                .as_deref()
                .is_none_or(|p| glob_matches(p, &f.path))
        })
        .collect();
    if files.is_empty() {
        return match args.path.as_deref() {
            Some(path) if is_outside_folder(project.root(), path) => {
                ToolResult::text(outside_folder_text(path))
            }
            _ => ToolResult::text("No files found matching the criteria."),
        };
    }
    let output = match args.format {
        FilesFormat::Flat => format_files_flat(&files, args.include_metadata),
        FilesFormat::Grouped => format_files_grouped(&files, args.include_metadata),
        FilesFormat::Tree => format_files_tree(&files, args.include_metadata, args.max_depth),
    };
    ToolResult::text(truncate_output(&output))
}
