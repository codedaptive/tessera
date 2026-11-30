//! `<program> grep`: search the indexed files and group the hits by symbol (fork grep-command.ts `runGrepCommand`).

use super::grep_usage::grep_usage;
use super::open_grep_project::open_grep_project;
use super::parse_grep_args::parse_grep_args;
use super::write_grep_answer::write_grep_answer;
use ::cli_support::Glyphs;
use ::server_core::projects::ProjectHandle;
use ::tool_grep::grep::grep_index;
use ::tool_support::folder::{is_outside_folder, is_partial_folder, outside_folder_text};
use ::tool_support::text_search::{GrepError, GrepOptions};
use std::io::Write;
use std::path::Path;

/// Runs `grep` on `args` (the words after the command) from `cwd` and returns the exit code: 0 for an answer,
/// zero hits included; 1 with `✗` lines on `err` for bad arguments (plus the usage), a missing index, a bad
/// pattern or scope, or a failed search. It calls `grep_index` and the grep formatters rather than the MCP
/// handler, which answers a bad pattern, a bad scope and zero hits alike as success text, where the exit codes
/// tell them apart. An `--in` scope with nothing indexed under it that lies outside a partial folder
/// (`is_outside_folder`) is reported as `outside_folder_text`, still exit 1: the CLI says it cannot search there,
/// where the MCP form answers it as success text since MCP has no exit code. An answer from a partial folder
/// (`is_partial_folder`) carries the partial-index sign. The CLI has no session, so there is no focus. `_glyphs` is
/// unused: the lines carry a literal `✗`.
pub fn grep_command(
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_grep_args(args) {
        Ok(parsed) => parsed,
        Err(error) => {
            let _ = write!(err, "✗ {error}\n{}", grep_usage());
            return 1;
        }
    };
    let project = match open_grep_project(parsed.project_path.as_deref(), cwd) {
        Ok(project) => project,
        Err(line) => {
            let _ = writeln!(err, "{line}");
            return 1;
        }
    };
    let options = GrepOptions {
        in_prefix: parsed.in_prefix,
        fixed: parsed.fixed,
        ignore_case: parsed.ignore_case,
        strict: parsed.strict,
        ..GrepOptions::default()
    };
    let answer = match (
        grep_index(&project, &parsed.pattern, &options),
        options.in_prefix.as_deref(),
    ) {
        (Err(GrepError::Scope(_)), Some(prefix)) if is_outside_folder(project.root(), prefix) => {
            Err(GrepError::Scope(outside_folder_text(prefix)))
        }
        (answer, _) => answer,
    };
    let partial = answer.is_ok() && is_partial_folder(project.root());
    write_grep_answer(answer, &parsed.pattern, parsed.json, partial, out, err)
}
