//! `xiu_command`: one Xiu command run from the working directory, the body every Xiu command but `parse-check`
//! shares.
//!
//! It needs the real machine server, so it is owed no unit test (rule 11). Its refusals are `parse_xiu_cli_args`',
//! tested there and, for each command's missing operand, through the command's function; its answers need a real
//! server, which the integration tests in crates/tessera/tests/cli/xiu_commands.rs,
//! crates/tessera/tests/server/xiu_part_b.rs and crates/tessera/tests/server/xiu_part_c.rs run.

use super::super::ask_tool_form::ask_tool_form;
use super::parse_xiu_cli_args::parse_xiu_cli_args;
use super::write_xiu_answer::write_xiu_answer;
use super::xiu_form::XiuForm;
use ::shared::git::resolve_path;
use std::io::Write;
use std::path::Path;

/// Runs `form` on `args` (the words after the command) from `cwd` and returns the exit code. A refusal of the
/// arguments is its one `error:` line on `err`, exit 1, before any server contact. Otherwise the machine server
/// answers `form.tool` with `form.tool_args` of the operands for `--path` (default `cwd`) from the nearest index
/// (`ask_tool_form`), and `write_xiu_answer` writes the answer; a failed call is its `✗` line on `err`, exit 1.
pub(crate) fn xiu_command(
    form: &XiuForm,
    args: &[String],
    cwd: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_xiu_cli_args(form, args) {
        Ok(parsed) => parsed,
        Err(line) => {
            let _ = writeln!(err, "{line}");
            return 1;
        }
    };
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
    match ask_tool_form(form.tool, (form.tool_args)(&parsed.operands), &start, err) {
        Ok(result) => write_xiu_answer(&result, parsed.json, &form.render, out, err),
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
