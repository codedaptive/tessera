//! `Tool` methods: shared admission, then `answer_imports` on the project it opened.
//!
//! No sibling test: it only hands the opened project to `handle_imports` or `answer_imports`.
//! `zit_imports_rust_use_statements` (crates/tessera/tests/server/xiu_part_c.rs) calls `call` through the tool registry.

use super::{answer_imports, handle_imports, imports_tool::ImportsTool};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for ImportsTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call_with_answer(call, false, handle_imports)
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.project.call_with_session_answer(call, session, |project, args, _| {
            answer_imports(project, args, session.fresh_sync)
        })
    }
}
