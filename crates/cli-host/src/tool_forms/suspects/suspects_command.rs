//! `tessera suspects`: the call edges the resolver bound by name only (fork resolution/extension.ts
//! `registerSuspectsCommand`), answered by the machine server's `codegraph_suspects` (server spec rule 39).

use super::parse_suspects_cli_args::parse_suspects_cli_args;
use super::suspects_handler_args::suspects_handler_args;
use super::write_suspects_result::write_suspects_result;
use ::cli_support::{ask_server_tool, nearest_codegraph_folder, ControlFailure, Glyphs};
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

/// Runs `suspects` on `args` (the words after the command) from `cwd` and returns the exit code. In order: the
/// arguments are parsed, `--limit` then `--edges` checked, and the nearest index data folder at or above `--path`
/// (default `cwd`) found (`nearest_codegraph_folder`, which opens no database), all before the server is contacted;
/// then the server runs `codegraph_suspects` with that index root, and an index it finds not initialized is
/// reported as no index at all.
/// `projectPath` is the index root itself, so the server's call guard admits it under the anchor of the same root
/// and its worktree check finds no mismatch to prepend a notice for. The server's answer already carries the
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
        let mut arguments = suspects_handler_args(&parsed)?;
        let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
        let no_index = format!(
            "✗ No CodeGraph index at or above {}. Run `{PROGRAM_NAME} init` in the project first.",
            start.display()
        );
        let root = nearest_codegraph_folder(&start).ok_or_else(|| no_index.clone())?;
        arguments.insert("projectPath".to_string(), Value::String(root.to_string_lossy().into_owned()));
        let env = |name: &str| std::env::var(name).ok();
        ask_server_tool(&env, "codegraph_suspects", arguments, &root, &root, err)
            .map(|result| (result, parsed.json))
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
