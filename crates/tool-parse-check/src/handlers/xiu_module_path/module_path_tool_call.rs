//! `Tool` methods: shared admission, then `handle_module_path` on the project it opened.
//!
//! No sibling test: it only hands the opened project to `handle_module_path`; no test calls it, since
//! `tool_registry()` does not register the tool yet and the ZITs call `answer_module_path` directly.

use super::{handle_module_path, module_path_tool::ModulePathTool};
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use serde_json::Value;

impl Tool for ModulePathTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project.call_with_answer(call, false, handle_module_path)
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        self.project.call_with_session_answer(call, session, handle_module_path)
    }
}
