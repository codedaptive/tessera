//! CLI-specific filtering and output for indexed files, read in one state of the index.

use super::super::graph::write_answer_end;
use super::super::support::NavArgs;
use super::{print_files_json, render_files};
use ::cli_support::Glyphs;
use ::shared::FileRecord;
use ::server_core::projects::ProjectHandle;
use ::shared::PROGRAM_NAME;
use ::store::{LayerState, StateRead, StoreError};
use ::tool_nav::handlers::files::glob_matches;
use ::tool_support::completeness::{
    index_state_line, stale_block, stale_files, unsettled_json, unsettled_text,
};
use ::tool_support::folder::{
    is_outside_folder, is_partial_folder, outside_folder_text, PARTIAL_INDEX_SIGN,
};
use ::tool_support::project::IndexedProject;
use std::io::{self, Write};

/// Lists indexed records with the fork's info glyphs and text formatting
/// (`codegraph.ts:1979-2087` at `4fdda779`), distinct from the MCP tool's output. The records and the listing are read
/// in one state of the index (`IndexedProject::read_state`; SPEC-codegraph-server rule 54). A set `--filter` that
/// matches nothing and lies outside the partial folder answers `outside_folder_text` in place of the no-match line.
/// Every text answer, the info answers included, ends with one blank line, a `Stale:` line per listed file that
/// differs on disk (`stale_files`) and the `Index:` lines of that state (rule 53); under `--json` the answer is the
/// fork's alone. A read that never settled is `unsettled_text` (`unsettled_json` under `--json`). Every answer from
/// a partial folder is followed by `PARTIAL_INDEX_SIGN`: on stderr after the JSON list, after a blank line on stdout
/// after a text answer.
pub(crate) fn files_command(
    project: &IndexedProject,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let filter = options
        .options
        .get("--filter")
        .filter(|filter| !filter.is_empty())
        .map(String::as_str);
    let read = project
        .read_state(|p| listed_files(p, filter, options))
        .map_err(|error| error.to_string())?;
    let json = options.options.contains_key("--json");
    let json_list = match read {
        StateRead::Read { value, states } => {
            write_answer(project, value.as_deref(), &states, filter, options, glyphs, out)
        }
        StateRead::Unsettled { states } => {
            let text = if json { unsettled_json(&states) } else { unsettled_text(&states) };
            writeln!(out, "{text}").map(|()| json)
        }
    }
    .map_err(|error| error.to_string())?;
    if is_partial_folder(project.root()) {
        let signed = if json_list {
            writeln!(err, "{PARTIAL_INDEX_SIGN}")
        } else {
            writeln!(out, "\n{PARTIAL_INDEX_SIGN}")
        };
        signed.map_err(|error| error.to_string())?;
    }
    Ok(0)
}

/// One try of the read: the indexed records under `filter` (a path prefix) that match `--pattern` (the fork's
/// unanchored glob), in the store's order; `None` when nothing is indexed.
fn listed_files(
    project: &IndexedProject,
    filter: Option<&str>,
    options: &NavArgs,
) -> Result<Option<Vec<FileRecord>>, StoreError> {
    let all = project.graph().store().all_files()?;
    if all.is_empty() {
        return Ok(None);
    }
    let pattern = options
        .options
        .get("--pattern")
        .filter(|pattern| !pattern.is_empty());
    Ok(Some(
        all.into_iter()
            .filter(|file| {
                filter.is_none_or(|filter| {
                    file.path.starts_with(filter) || file.path.starts_with(&format!("./{filter}"))
                })
            })
            .filter(|file| pattern.is_none_or(|pattern| glob_matches(pattern, &file.path)))
            .collect(),
    ))
}

/// Writes the answer on `out` and returns whether it is the JSON list.
fn write_answer(
    project: &IndexedProject,
    listed: Option<&[FileRecord]>,
    states: &[LayerState],
    filter: Option<&str>,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<bool> {
    let c = &glyphs.colors;
    let info = c.paint(c.blue, glyphs.info);
    let json = options.options.contains_key("--json");
    let files: Vec<&FileRecord> = listed.unwrap_or_default().iter().collect();
    let mut body = Vec::new();
    match listed {
        None => writeln!(
            body,
            "{info} No files indexed. Run \"{PROGRAM_NAME} index\" first."
        )?,
        Some([]) => {
            let text = match filter {
                Some(filter) if is_outside_folder(project.root(), filter) => {
                    outside_folder_text(filter)
                }
                _ => "No files found matching the criteria.".to_string(),
            };
            writeln!(body, "{info} {text}")?;
        }
        Some(_) if json => {
            print_files_json(&files, out)?;
            return Ok(true);
        }
        Some(_) => render_files(&files, options, glyphs, &mut body)?,
    }
    if json {
        out.write_all(&body)?;
        return Ok(false);
    }
    let stale = stale_files(project.root(), listed.unwrap_or_default());
    let end = format!("{}{}\n", stale_block(&stale), index_state_line(states));
    write_answer_end(&String::from_utf8_lossy(&body), &end, out)?;
    Ok(false)
}
