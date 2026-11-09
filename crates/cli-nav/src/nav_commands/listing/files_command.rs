//! CLI-specific filtering and output for indexed files.

use super::super::support::{js_parse_int, NavArgs};
use super::{print_file_list, print_file_tree, print_files_json};
use ::cli_support::Glyphs;
use ::shared::FileRecord;
use ::shared::PROGRAM_NAME;
use ::tool_nav::handlers::files::glob_matches;
use ::tool_support::project::IndexedProject;
use std::io::{self, Write};

/// Lists indexed records with the fork's info glyphs and text formatting
/// (`codegraph.ts:1979-2087` at `4fdda779`), distinct from the MCP tool's output.
pub(crate) fn files_command(
    project: &IndexedProject,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let c = &glyphs.colors;
    let all = project
        .graph()
        .store()
        .all_files()
        .map_err(|error| error.to_string())?;
    if all.is_empty() {
        writeln!(
            out,
            "{} No files indexed. Run \"{PROGRAM_NAME} index\" first.",
            c.paint(c.blue, glyphs.info)
        )
        .map_err(|error| error.to_string())?;
        return Ok(0);
    }
    let files: Vec<&FileRecord> = all
        .iter()
        .filter(|file| {
            options
                .options
                .get("--filter")
                .filter(|filter| !filter.is_empty())
                .is_none_or(|filter| {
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
        writeln!(
            out,
            "{} No files found matching the criteria.",
            c.paint(c.blue, glyphs.info)
        )
        .map_err(|error| error.to_string())?;
        return Ok(0);
    }
    if options.options.contains_key("--json") {
        print_files_json(&files, out).map_err(|error| error.to_string())?;
        return Ok(0);
    }
    render_files(&files, options, glyphs, out).map_err(|error| error.to_string())?;
    Ok(0)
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
                c.paint(c.bold, &format!("\nProject Structure ({} files):\n", files.len()))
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
