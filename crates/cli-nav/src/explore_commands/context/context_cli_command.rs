//! `ContextCliCommand`: the `context` command answered in the machine server (server spec rule 39).

use super::build_context_text::build_context_text;
use super::context_args::ContextArgs;
use super::parse_context_command::{parse_context_command, FAILURE};
use crate::nav_commands::support::{nav_error, warn_rebuild_in_progress};
use ::cli_support::{write_partial_index_sign, GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use ::tool_support::folder::is_partial_folder;
use ::tool_support::project::{with_indexed_project, IndexedProject};
use std::io::Write;
use std::path::Path;

/// The `context` command's `CliCommand`, registered under `context`.
pub struct ContextCliCommand;

impl CliCommand for ContextCliCommand {
    /// What `context_command` prints for the request's words (`parse_context_command`), computed on the index at
    /// its `index_root`, opened through the server's table (never closed here: the table holds it): the warning of
    /// a rebuild in progress on stderr, then the task's context (`build_context_text`) and a newline on stdout,
    /// followed for a partial folder by `PARTIAL_INDEX_SIGN` (`write_partial_index_sign`: on stderr for
    /// `--format json`, after a blank line on stdout for markdown). A failure to open, build or write is
    /// `Context build failed: <why>` after the error glyph, exit 1. Glyphs are the request's.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let request = call.request;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
            Ok(choice) => answer_context(call, &choice.glyphs(), &mut out, &mut err),
            Err(error) => nav_error(&ASCII_GLYPHS, &mut err, &format!("{FAILURE}: invalid glyphs: {error}")),
        };
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

/// Parses the request's words, opens its index root and prints the context; the exit status.
fn answer_context(call: &CliCommandCall<'_>, glyphs: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let parsed = match parse_context_command(&call.request.args, glyphs, out, err) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let root = &call.request.index_root;
    let printed = call.projects.open(root).and_then(|handle| {
        with_indexed_project(handle.as_ref(), |project| print_context(project, root, &parsed, glyphs, out, err))
            .unwrap_or_else(|| Err(format!("the project at {} is not an indexed project", root.display())))
    });
    match printed {
        Ok(()) => 0,
        Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
    }
}

/// The rebuild warning, the context text and its newline, and a partial folder's sign.
fn print_context(
    project: &IndexedProject,
    root: &Path,
    parsed: &ContextArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), String> {
    warn_rebuild_in_progress(root, glyphs, err)?;
    let answer = format!(
        "{}\n",
        build_context_text(project, &parsed.task, parsed.max_nodes, parsed.include_code, parsed.json)?
    );
    out.write_all(answer.as_bytes()).map_err(|error| error.to_string())?;
    if !is_partial_folder(root) {
        return Ok(());
    }
    write_partial_index_sign(&answer, parsed.json, out, err).map_err(|error| error.to_string())
}
