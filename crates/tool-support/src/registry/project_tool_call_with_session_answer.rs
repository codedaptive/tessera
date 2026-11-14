//! `ProjectTool::call_with_session_answer`: the shared project path with a session's trusted context.
use super::project_tool::ProjectTool;
use crate::project::IndexedProject;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use serde_json::{Map, Value};

impl ProjectTool {
    /// `answer_call` with the session's builder presence and its fresh-sync handle, so a `fresh: true`
    /// wait syncs the project root through the session's builder when it has one.
    pub fn call_with_session_answer(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
        answer: impl FnOnce(
            &IndexedProject,
            &Map<String, Value>,
            Option<&WorktreeIndexMismatch>,
        ) -> ToolResult,
    ) -> Result<ToolResult, String> {
        self.answer_call(call, session.has_builder, session.fresh_sync, answer)
    }
}
