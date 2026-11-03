//! `Tool` requires these methods together. Only the session entry reads listing policy; neither entry touches history.
use serde_json::Value;
use crate::server::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use crate::tools::handlers::explore::handle_explore_with_capabilities;
use super::explore_tool::ExploreTool;

impl Tool for ExploreTool {
    fn name(&self) -> &str { self.project.name }

    fn definition(&self) -> Value { (self.project.definition)() }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call(call)
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        let node_listed = session.allowlist.is_listed("codegraph_node");
        self.project.call_with_answer(call, |project, args, mismatch| {
            handle_explore_with_capabilities(project, args, mismatch, node_listed)
        })
    }
}
