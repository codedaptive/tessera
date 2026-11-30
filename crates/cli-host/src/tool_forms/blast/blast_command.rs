//! `<program> blast`: what depends on the lines changed since a base ref (fork blast/extension.ts
//! `registerBlastCommand`).

use super::super::open_tool_form_project::open_tool_form_project;
use super::super::write_tool_form_result::write_tool_form_result;
use super::blast_handler_args::blast_handler_args;
use super::parse_blast_argv::parse_blast_argv;
use super::refuse_blast_args::refuse_blast_args;
use ::cli_support::Glyphs;
use ::repo_state::GitVcs;
use ::server_core::projects::ProjectHandle;
use ::shared::git::resolve_path;
use ::tool_blast::handlers::blast::handle_blast;
use ::tool_support::folder::{append_partial_index_sign, is_partial_folder};
use std::io::Write;
use std::path::Path;

/// Runs `blast` on `args` (the words after the command) from `cwd` and returns the exit code. What the fork's
/// commander refuses (`refuse_blast_args`: an unknown option, a positional, a missing value) is reported first, as
/// commander's `error:` line; then a flag parse error (`parse_blast_argv`'s `✗` line, e.g. `-b --format=json`);
/// then the index for `--path` (default `cwd`) is opened (`open_tool_form_project`) and `handle_blast` answers, which
/// checks `--format` and `--depth` itself, so a missing index is reported before a bad value. A successful answer
/// from a partial folder (`is_partial_folder`) carries the partial-index sign, on `err` under `--format json`. 0 with
/// the report on `out`; 1 with the error line on `err`. `_glyphs` is unused: the `✗` lines carry a literal `✗`.
pub fn blast_command(
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    if let Some(line) = refuse_blast_args(args) {
        let _ = writeln!(err, "{line}");
        return 1;
    }
    let parsed = parse_blast_argv(args);
    if let Some(error) = &parsed.error {
        let _ = writeln!(err, "{error}");
        return 1;
    }
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
    match open_tool_form_project(&GitVcs::default(), &start) {
        Ok(project) => {
            let result = handle_blast(&project, &blast_handler_args(&parsed), None);
            let partial = !result.is_error && is_partial_folder(project.root());
            let json = parsed.format.as_deref() == Some("json");
            write_tool_form_result(&append_partial_index_sign(result, partial), json, out, err)
        }
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
