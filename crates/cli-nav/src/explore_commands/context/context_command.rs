//! `context <task...>`: relevant symbols, relationships and code blocks for a task, as markdown or JSON
//! (`codegraph.ts:1630-1677` at `4fdda779`), asked of the machine server.

use super::parse_context_command::{parse_context_command, FAILURE};
use crate::nav_commands::support::{nav_error, nav_start, not_initialized_text};
use ::cli_support::{ask_server_command, nearest_codegraph_folder, ControlFailure, GlyphChoice, Glyphs};
use ::server_core::protocol::CliCommandRequest;
use std::io::Write;
use std::path::Path;

/// Parses `args` (usage errors, help, a missing task, an unknown format and a bad max-nodes value are answered
/// here, before any index is looked for), then has the machine server answer (`ContextCliCommand`, server spec rule
/// 39): the index root is the nearest `.codegraph` folder at or above `--path` resolved against `cwd` (`nav_start`),
/// found without opening an index, and the server's stdout and stderr are printed as they are. Exit 1 for an
/// uninitialized project (no folder, or the server finds no initialized index in it), a server that cannot be
/// reached or asked, or any failure the server reports; otherwise the server's exit status.
pub fn context_command(
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_context_command(args, glyphs, out, err) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let start = nav_start(parsed.path.as_deref(), cwd);
    let Some(index_root) = nearest_codegraph_folder(&start) else {
        return nav_error(glyphs, err, &not_initialized_text("context", &start));
    };
    let request = CliCommandRequest {
        command: "context".to_string(),
        args: args.to_vec(),
        launch_dir: cwd.to_path_buf(),
        index_root,
        glyphs: serde_json::json!(GlyphChoice::of(glyphs)),
        // The server-side answer reads no environment variable of the command's.
        env: Default::default(),
        stdin: None,
    };
    match ask_server_command(&|name| std::env::var(name).ok(), &request, out, err) {
        Ok(code) => code,
        Err(ControlFailure::NotInitialized) => nav_error(glyphs, err, &not_initialized_text("context", &start)),
        Err(ControlFailure::Failed(why)) => nav_error(glyphs, err, &format!("{FAILURE}: {why}")),
    }
}
