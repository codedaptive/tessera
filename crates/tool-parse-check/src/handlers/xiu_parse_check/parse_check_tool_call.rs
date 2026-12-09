//! `Tool` methods: `handle_parse_check` on the call's arguments, from the root `admit_call_root` admits.

use super::{handle_parse_check, parse_check_definition, parse_check_tool::ParseCheckTool};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::shared::sensitive_path::validate_project_path;
use ::tool_support::registry::admit_call_root;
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
        Ok(answer(call, false, None, None))
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        Ok(answer(call, session.has_builder, session.cli_index_root, session.cli_folder))
    }
}

/// The check from the admitted root (`projectPath` itself when no index is found: the check reads the project's
/// codegraph.json and, for a JSON file in a Shopify theme folder, the theme markers under it, no index), or the
/// root's refusal.
fn answer(call: &ToolCall, has_builder: bool, cli_index_root: Option<&Path>, cli_folder: Option<&str>) -> ToolResult {
    match admit_call_root(
        call,
        has_builder,
        cli_index_root,
        cli_folder,
        Some(&call.project_path),
        &[],
        validate_project_path,
    ) {
        Ok(root) => handle_parse_check(&call.args, root.as_deref()),
        Err(refusal) => refusal,
    }
}
