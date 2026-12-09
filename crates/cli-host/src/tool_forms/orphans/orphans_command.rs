//! `<program> orphans`: the symbols added since the merge base of a base ref and HEAD with no callers found (fork
//! orphans/extension.ts:37-67).

use super::super::ask_tool_form::ask_tool_form;
use super::super::write_tool_form_result::write_tool_form_result;
use super::orphans_answer::orphans_answer;
use super::orphans_tool_args::orphans_tool_args;
use super::parse_orphans_cli_args::parse_orphans_cli_args;
use ::cli_support::Glyphs;
use ::shared::git::resolve_path;
use ::tool_orphans::orphans::base_required;
use std::io::Write;
use std::path::Path;

/// Runs `orphans` on `args` (the words after the command) from `cwd` and returns the exit code. In order: the
/// arguments are parsed (commander's `error:` line on a refusal); a missing or empty `--base` is refused with
/// `base_required`'s line before any index is looked for (fork orphans/index.ts:72-74); then the machine server
/// answers `codegraph_orphans` for `--path` (default `cwd`) from the nearest index (`ask_tool_form`), a failed store
/// read as `✗ <message>` (`orphans_answer`; fork orphans/extension.ts:58-60). The server's answer from a partial
/// folder carries the partial-index sign, which `write_tool_form_result` writes on `err` under `--json`; a `✗`
/// answer drops it. 0 with the report on `out`; 1 with the `✗` line on `err`.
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
    match ask_tool_form("codegraph_orphans", orphans_tool_args(&parsed), &start, err) {
        Ok(result) => write_tool_form_result(&orphans_answer(result), parsed.json, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
