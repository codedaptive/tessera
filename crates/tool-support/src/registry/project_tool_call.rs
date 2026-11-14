//! `Tool` requires these methods in one implementation; project execution is shared in `answer_call`.
use super::project_tool::ProjectTool;
use crate::checkpoint::with_answer_checkpoint_properties;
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
        with_answer_checkpoint_properties((self.definition)())
    }

    /// Bare calls have no trusted engine context, so selection uses the no-builder rules and a `fresh`
    /// wait only measures.
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.call_with_answer(call, false, self.answer)
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.call_with_session_answer(call, session, self.answer)
    }
}
