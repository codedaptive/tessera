//! `tessera suspects`: the call edges the resolver bound by name only (fork resolution/extension.ts
//! `registerSuspectsCommand`).

use super::open_suspects_project::open_suspects_project;
use super::parse_suspects_cli_args::parse_suspects_cli_args;
use super::suspects_handler_args::suspects_handler_args;
use super::write_suspects_result::write_suspects_result;
use ::cli_support::Glyphs;
use ::server_core::projects::ProjectHandle;
use ::tool_support::folder::{append_partial_index_sign, is_partial_folder};
use ::tool_suspects::handlers::suspects::handle_suspects;
use std::io::Write;
use std::path::Path;

/// Runs `suspects` on `args` (the words after the command) from `cwd` and returns the exit code. In order: the
/// arguments are parsed, `--limit` then `--edges` checked, the index for `--path` (default `cwd`) found and
/// opened, and `handle_suspects` answers; a successful answer from a partial folder (`is_partial_folder`) carries the
/// partial-index sign, on `err` under `--json`. 0 with the report on `out`; 1 with the first failure's line on `err`.
/// `_glyphs` is unused: the lines carry a literal `✗`.
pub fn suspects_command(
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let answer = parse_suspects_cli_args(args).and_then(|parsed| {
        let handler_args = suspects_handler_args(&parsed)?;
        let project = open_suspects_project(parsed.path.as_deref(), cwd)?;
        let result = handle_suspects(&project, &handler_args, None);
        let partial = !result.is_error && is_partial_folder(project.root());
        Ok((append_partial_index_sign(result, partial), parsed.json))
    });
    match answer {
        Ok((result, json)) => write_suspects_result(&result, json, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
