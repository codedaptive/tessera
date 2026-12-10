//! The server side of the navigation commands: `node --json`, `files`, `query`, `callers`, `callees`, `impact`,
//! `implementations` and `cycles`, answered in the machine server (server spec rule 39, third bullet).

use super::cycles::answer_cycles;
use super::listing::files_command;
use super::nav_command_form;
use super::signed_answer;
use super::support::{nav_error, parse_nav_args, warn_rebuild_in_progress};
use ::cli_support::{GlyphChoice, Glyphs};
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use ::tool_support::project::with_indexed_project;
use std::io::Write;
use std::path::Path;

/// The `CliCommand` registered under each navigation command's name. It renders with the command's own renderers,
/// in the glyphs the CLI sent, from the server's open project at the request's index root in the request's data folder.
pub struct NavCliCommand;

impl CliCommand for NavCliCommand {
    /// Parses the request's words as the CLI did (a parse error is its message on stderr, exit 1), opens the index
    /// root in the request's data folder (`folder`, its raw `CODEGRAPH_DIR`) through the server's open-project table
    /// (`open_in`; never closed here: the table holds it), writes
    /// `warn_rebuild_in_progress`'s warning (read in the request's data folder) on stderr while another process
    /// rebuilds the root, then answers: `files` with
    /// `files_command`, `cycles` with `answer_cycles`, the others with `signed_answer`, which adds a partial folder's
    /// sign. After the answer on an open project, whatever its outcome, it empties the project's graph error slot,
    /// so a later call on the cached project never reports this call's store error. A failed open or read is
    /// `<failure prefix>: <why>` after the error glyph, exit 1. A `glyphs` value that is not a glyph choice is a line
    /// on stderr and exit 1.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let request = call.request;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
            Ok(choice) => answer_command(
                &request.command,
                &request.args,
                &call.index_root,
                request.folder.as_deref(),
                &call.projects,
                &choice.glyphs(),
                &mut out,
                &mut err,
            ),
            Err(error) => {
                let _ = writeln!(err, "{} failed: the request's glyphs are not a glyph choice: {error}", request.command);
                1
            }
        };
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

fn answer_command(
    command: &str,
    args: &[String],
    root: &Path,
    folder: Option<&str>,
    projects: &OpenProjects,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let Some((declarations, positional_limit, failure)) = nav_command_form(command) else {
        let _ = writeln!(err, "{command} is not a navigation command");
        return 1;
    };
    let options = match parse_nav_args(command, args, declarations, positional_limit) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    let answered = projects.open_in(root, folder).and_then(|handle| {
        with_indexed_project(handle.as_ref(), |project| {
            let result = (|| {
                warn_rebuild_in_progress(root, folder, glyphs, err)?;
                match command {
                    "files" => files_command(project, &options, glyphs, out, err),
                    "cycles" => answer_cycles(project, &options, glyphs, out),
                    _ => signed_answer(command, project, root, &options, glyphs, out, err),
                }
            })();
            // The table keeps this project open for later calls, and its graph error slot with it: empty the slot
            // on every outcome so a store error this call met but did not report never surfaces in a later call.
            let _ = project.graph().take_error();
            result
        })
        .unwrap_or_else(|| Err(format!("the project at {} is not an indexed project", root.display())))
    });
    match answered {
        Ok(status) => status,
        Err(error) => nav_error(glyphs, err, &format!("{failure}: {error}")),
    }
}
