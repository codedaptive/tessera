//! `Tool` methods: `handle_parse_check` on the call's arguments, from the root `parse_check_root` picks.

use super::{handle_parse_check, parse_check_definition, parse_check_root, parse_check_tool::ParseCheckTool};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use serde_json::Value;
use std::path::Path;

impl Tool for ParseCheckTool {
    fn name(&self) -> &str {
        "codegraph_parse_check"
    }

    fn definition(&self) -> Value {
        parse_check_definition()
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        Ok(answer(call, false, None))
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        Ok(answer(call, session.has_builder, session.cli_index_root))
    }
}

/// The check from the picked root, or the root's refusal.
fn answer(call: &ToolCall, has_builder: bool, cli_index_root: Option<&Path>) -> ToolResult {
    match parse_check_root(call, has_builder, cli_index_root) {
        Ok(root) => handle_parse_check(&call.args, Some(&root)),
        Err(refusal) => refusal,
    }
}
