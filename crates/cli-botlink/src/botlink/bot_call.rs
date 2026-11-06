//! `botlink call`.

use super::{bot_frame, bot_reply_result, is_tool_error, BotExit, BotOutcome, BotTransport};
use ::server_core::allowlist::short_tool_name;
use serde_json::{json, Value};

/// One `tools/call` of `tool` with `arguments`; stdout is the tool's raw MCP result object (`content`, and
/// `isError` when set), never unwrapped, exit 2 when `isError` is true and 0 otherwise, as mootx01's botLink.
/// `tool` is named with or without `codegraph_` (`explore` and `codegraph_explore` call the same tool), as
/// mootx01's botLink prefixes its verbs; a tool registered without the prefix is reached through `rpc`.
/// `projectPath` is the server's to require: a call without it is answered by the server's call guard with
/// "missing argument: root path to the code you wish to query", success-shaped as for every client, and so
/// exit 0. A JSON-RPC error (an unknown tool) or a failed exchange is exit 1 (`bot_reply_result`).
pub fn bot_call(transport: &mut BotTransport, tool: &str, arguments: &Value) -> BotOutcome {
    let name = format!("codegraph_{}", short_tool_name(tool));
    let frame = bot_frame(
        1,
        "tools/call",
        json!({"name": name, "arguments": arguments}),
    );
    match bot_reply_result((transport.send)(&frame, true), "tools/call") {
        Err(outcome) => outcome,
        Ok(result) => BotOutcome {
            exit: if is_tool_error(&result) {
                BotExit::ToolError
            } else {
                BotExit::Ok
            },
            stdout: Some(result),
        },
    }
}
