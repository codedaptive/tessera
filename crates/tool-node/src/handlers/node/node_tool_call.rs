//! `Tool` methods: shared admission, then `codegraph_node`'s answer on the project it opened.
//! No sibling test: it needs a real indexed project. The node rows of
//! crates/tessera/tests/tools/tool_stale_catch_up.rs (session and bare calls) prove it.

use super::{handle_node_in_session::handle_node_in_session, node_tool::NodeTool};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for NodeTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call(call)
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        self.project
            .call_with_session_answer(call, session, |project, args, mismatch| {
                handle_node_in_session(project, args, mismatch, session.fresh_sync)
            })
    }
}
