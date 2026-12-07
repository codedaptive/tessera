//! `<program> suspects`: the call edges the resolver bound by name only (fork resolution/extension.ts
//! `registerSuspectsCommand`), answered by the machine server's `codegraph_suspects` (server spec rule 39).

use super::parse_suspects_cli_args::parse_suspects_cli_args;
use super::suspects_handler_args::suspects_handler_args;
use super::write_suspects_result::write_suspects_result;
use ::cli_support::{ask_server_tool, ControlFailure, Glyphs};
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

/// Runs `suspects` on `args` (the words after the command) from `cwd` and returns the exit code. In order: the
/// arguments are parsed and `--limit` then `--edges` checked, before the server is contacted; then the server runs
/// `codegraph_suspects` on the nearest initialized index at or above `--path` (default `cwd`), and none is
/// reported as no index at all. No `projectPath` is sent: the server sets it to the index root it picks, so its
/// call guard admits it under the anchor of the same root and its worktree check finds no mismatch to prepend a
/// notice for. The server's answer already carries the
/// partial-index sign for a partial folder. 0 with the report on `out`; 1 with the first failure's line on `err`.
/// `_glyphs` is unused: the lines carry a literal `✗`.
pub fn suspects_command(
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let asked = parse_suspects_cli_args(args).and_then(|parsed| {
        let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
        let no_index = format!(
            "✗ No CodeGraph index at or above {}. Run `{PROGRAM_NAME} init` in the project first.",
            start.display()
        );
        let env = |name: &str| std::env::var(name).ok();
        ask_server_tool(&env, "codegraph_suspects", suspects_handler_args(&parsed)?, &start, err)
            .map(|(result, _)| (result, parsed.json))
            .map_err(|failure| match failure {
                ControlFailure::NotInitialized => no_index,
                ControlFailure::Failed(why) => format!("✗ suspects failed: {why}"),
            })
    });
    match asked {
        Ok((result, json)) => write_suspects_result(&result, json, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
