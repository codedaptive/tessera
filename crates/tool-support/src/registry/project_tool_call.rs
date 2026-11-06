//! `Tool` requires these methods in one implementation; project execution is shared in `call_with_answer`.
use super::project_tool::ProjectTool;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use serde_json::Value;

impl Tool for ProjectTool {
    fn name(&self) -> &str {
        self.name
    }

    fn definition(&self) -> Value {
        (self.definition)()
    }

    /// Bare calls have no trusted engine context, so selection uses the no-builder rules.
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.call_with_answer(call, false, self.answer)
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.call_with_answer(call, session.has_builder, self.answer)
    }
}
