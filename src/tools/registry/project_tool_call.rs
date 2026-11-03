//! `Tool` requires these methods in one implementation; project execution is shared in `call_with_answer`.
use serde_json::Value;
use crate::server::protocol::{Tool, ToolCall, ToolResult};
use super::project_tool::ProjectTool;

impl Tool for ProjectTool {
    fn name(&self) -> &str { self.name }

    fn definition(&self) -> Value { (self.definition)() }

    /// Ordinary handlers receive the stable ProjectAnswer function through the shared project-call path.
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.call_with_answer(call, self.answer)
    }
}
