//! `ask_tool_form`: the index pick and server call the blast and orphans forms share.
//!
//! Owed no unit test of its own: its no-index line and everything else it does need a real server, which
//! crates/tessera/tests/cli/tool_form_commands.rs and crates/tessera/tests/server/orphans_cli.rs run.

use ::cli_support::{ask_server_tool, nearest_codegraph_folder, ControlFailure};
use ::server_core::protocol::ToolResult;
use ::shared::PROGRAM_NAME;
use serde_json::{Map, Value};
use std::io::Write;
use std::path::Path;

/// The machine server's answer of `tool` run with `arguments` and `projectPath` set to `start`, from the nearest
/// index data folder at or above `start` (`nearest_codegraph_folder`, which opens no database). That root is also
/// the call's launch dir, so the session's repository check admits the index it names. The server checks the
/// index is initialized and runs the nested-repo check (`ToolFormIndexGate`). Err is the whole stderr line without
/// its newline: `✗ no CodeGraph index at <start> — run `<program> init` first` with no data folder, an
/// uninitialized index or a nested repository it does not cover; else `✗ ` and why the server could not answer.
pub(crate) fn ask_tool_form(
    tool: &str,
    mut arguments: Map<String, Value>,
    start: &Path,
    err: &mut dyn Write,
) -> Result<ToolResult, String> {
    let no_index = || format!("✗ no CodeGraph index at {} — run `{PROGRAM_NAME} init` first", start.display());
    let root = nearest_codegraph_folder(start).ok_or_else(no_index)?;
    arguments.insert("projectPath".to_string(), Value::String(start.to_string_lossy().into_owned()));
    let env = |name: &str| std::env::var(name).ok();
    ask_server_tool(&env, tool, arguments, &root, &root, err).map_err(|failure| match failure {
        ControlFailure::NotInitialized => no_index(),
        ControlFailure::Failed(why) => format!("✗ {why}"),
    })
}
