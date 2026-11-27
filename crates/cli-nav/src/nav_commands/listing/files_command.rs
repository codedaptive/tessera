//! CLI-specific filtering and output for indexed files.

use super::super::support::{js_parse_int, NavArgs};
use super::{print_file_list, print_file_tree, print_files_json};
use ::cli_support::Glyphs;
use ::server_core::projects::ProjectHandle;
use ::shared::FileRecord;
use ::shared::PROGRAM_NAME;
use ::tool_nav::handlers::files::glob_matches;
use ::tool_support::folder::{
    is_outside_folder, is_partial_folder, outside_folder_text, PARTIAL_INDEX_SIGN,
};
use ::tool_support::project::IndexedProject;
use std::io::{self, Write};

/// Lists indexed records with the fork's info glyphs and text formatting
/// (`codegraph.ts:1979-2087` at `4fdda779`), distinct from the MCP tool's output. A set `--filter` that matches
/// nothing and lies outside the partial folder answers `outside_folder_text` in place of the no-match line. Every
/// answer from a partial folder is followed by `PARTIAL_INDEX_SIGN`: on stderr after the JSON list, after a blank
/// line on stdout after a text answer.
pub(crate) fn files_command(
    project: &IndexedProject,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let json = write_answer(project, options, glyphs, out)?;
    if is_partial_folder(project.root()) {
        let signed = if json {
            writeln!(err, "{PARTIAL_INDEX_SIGN}")
        } else {
            writeln!(out, "\n{PARTIAL_INDEX_SIGN}")
        };
        signed.map_err(|error| error.to_string())?;
    }
    Ok(0)
}

/// Writes the answer on `out` and returns whether it is the JSON list.
fn write_answer(
    project: &IndexedProject,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<bool, String> {
    let c = &glyphs.colors;
    let info = c.paint(c.blue, glyphs.info);
    let all = project
        .graph()
        .store()
        .all_files()
        .map_err(|error| error.to_string())?;
    if all.is_empty() {
        writeln!(
            out,
            "{info} No files indexed. Run \"{PROGRAM_NAME} index\" first."
        )
        .map_err(|error| error.to_string())?;
        return Ok(false);
    }
    let filter = options
        .options
        .get("--filter")
        .filter(|filter| !filter.is_empty());
    let files: Vec<&FileRecord> = all
        .iter()
        .filter(|file| {
            filter.is_none_or(|filter| {
                file.path.starts_with(filter) || file.path.starts_with(&format!("./{filter}"))
            })
        })
        .filter(|file| {
            options
                .options
                .get("--pattern")
                .filter(|pattern| !pattern.is_empty())
                .is_none_or(|pattern| glob_matches(pattern, &file.path))
        })
        .collect();
    if files.is_empty() {
        let text = match filter {
            Some(filter) if is_outside_folder(project.root(), filter) => {
                outside_folder_text(filter)
            }
            _ => "No files found matching the criteria.".to_string(),
        };
        writeln!(out, "{info} {text}").map_err(|error| error.to_string())?;
        return Ok(false);
    }
    let json = options.options.contains_key("--json");
    let written = if json {
        print_files_json(&files, out)
    } else {
        render_files(&files, options, glyphs, out)
    };
    written.map_err(|error| error.to_string())?;
    Ok(json)
}

fn render_files(
    files: &[&FileRecord],
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let c = &glyphs.colors;
    let metadata = !options.options.contains_key("--no-metadata");
    match options
        .options
        .get("--format")
        .map(String::as_str)
        .unwrap_or("tree")
    {
        "flat" => print_file_list(files, false, metadata, glyphs, out)?,
        "grouped" => print_file_list(files, true, metadata, glyphs, out)?,
        _ => {
            // The bold span includes both newlines (`codegraph.ts:2086` at `4fdda779`).
            writeln!(
                out,
                "{}",
                c.paint(
                    c.bold,
                    &format!("\nProject Structure ({} files):\n", files.len())
                )
            )?;
            print_file_tree(
                files,
                metadata,
                options
                    .options
                    .get("--max-depth")
                    .filter(|depth| !depth.is_empty())
                    .map(|depth| js_parse_int(depth)),
                glyphs,
                out,
            )?;
        }
    }
    writeln!(out)
}
