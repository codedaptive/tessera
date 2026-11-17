//! `tessera orphans`: the symbols added since the merge base of a base ref and HEAD that nothing uses (fork
//! orphans/extension.ts:37-67).

use super::super::open_tool_form_project::open_tool_form_project;
use super::super::write_tool_form_result::write_tool_form_result;
use super::orphans_handler_args::orphans_handler_args;
use super::parse_orphans_cli_args::parse_orphans_cli_args;
use ::cli_support::Glyphs;
use ::repo_state::GitVcs;
use ::shared::git::resolve_path;
use ::tool_orphans::handlers::orphans::handle_orphans;
use std::io::Write;
use std::path::Path;

/// Runs `orphans` on `args` (the words after the command) from `cwd` and returns the exit code. In order: the
/// arguments are parsed (commander's `error:` line on a refusal), the index for `--path` (default `cwd`) is opened
/// (`open_tool_form_project`), and `handle_orphans` answers, which checks the base ref itself. 0 with the report on
/// `out`; 1 with the error line on `err`. `_glyphs` is unused: the `✗` lines carry a literal `✗`.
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
    // GAP: the fork refuses a missing or empty --base at this point, before the index is looked for (fork
    // orphans/index.ts:72-74). That check waits for tool-orphans to expose it (Orc #12646); until then a missing
    // base reaches `handle_orphans`, which answers its MCP guidance, and a missing index is reported first.
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
    match open_tool_form_project(&GitVcs::default(), &start) {
        Ok(project) => {
            write_tool_form_result(&handle_orphans(&project, &orphans_handler_args(&parsed), None), out, err)
        }
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
