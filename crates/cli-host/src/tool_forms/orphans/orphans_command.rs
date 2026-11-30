//! `<program> orphans`: the symbols added since the merge base of a base ref and HEAD that nothing uses (fork
//! orphans/extension.ts:37-67).

use super::super::open_tool_form_project::open_tool_form_project;
use super::super::write_tool_form_result::write_tool_form_result;
use super::orphans_answer::orphans_answer;
use super::orphans_text_args::orphans_text_args;
use super::parse_orphans_cli_args::parse_orphans_cli_args;
use ::cli_support::Glyphs;
use ::repo_state::GitVcs;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::shared::git::resolve_path;
use ::tool_orphans::handlers::orphans::orphans_text;
use ::tool_orphans::orphans::base_required;
use ::tool_support::folder::{append_partial_index_sign, is_partial_folder};
use std::io::Write;
use std::path::Path;

/// Runs `orphans` on `args` (the words after the command) from `cwd` and returns the exit code. In order: the
/// arguments are parsed (commander's `error:` line on a refusal); a missing or empty `--base` is refused with
/// `base_required`'s line before any index is looked for (fork orphans/index.ts:72-74); the index for `--path`
/// (default `cwd`) is opened (`open_tool_form_project`); and `orphans_text` answers, a failed store read as
/// `✗ <message>` (fork orphans/extension.ts:58-60). An answer from a partial folder (`is_partial_folder`) carries the
/// partial-index sign, on `err` under `--json`; a `✗` answer drops it (`write_tool_form_result`). 0 with the report
/// on `out`; 1 with the `✗` line on `err`.
/// `_glyphs` is unused: the `✗` lines carry a literal `✗`.
pub fn orphans_command(
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_orphans_cli_args(args) {
        Ok(parsed) => parsed,
        Err(line) => {
            let _ = writeln!(err, "{line}");
            return 1;
        }
    };
    if let Some(line) = base_required(parsed.base.as_deref()) {
        let _ = writeln!(err, "{line}");
        return 1;
    }
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
    match open_tool_form_project(&GitVcs::default(), &start) {
        Ok(project) => {
            let result = ToolResult::text(orphans_answer(orphans_text(
                &project,
                &orphans_text_args(&parsed),
            )));
            let partial = is_partial_folder(project.root());
            write_tool_form_result(
                &append_partial_index_sign(result, partial),
                parsed.json,
                out,
                err,
            )
        }
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
