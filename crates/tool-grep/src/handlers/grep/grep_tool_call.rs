//! `Tool` methods share admission, then apply grep-mcp.ts `resolveRoot` inside the answer closure.
use super::{grep_tool::GrepTool, handle_grep::handle_grep};
use ::server_core::anchor::index_root_admission;
use ::server_core::anchor::nearest_index_root;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::handlers::error_result;
use ::tool_support::project::with_indexed_project;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

impl Tool for GrepTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        (self.project.definition)()
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project
            .call_with_answer(call, false, |project, args, mismatch| {
                answer_from_nearest(call, project, args, mismatch)
            })
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        self.project
            .call_with_answer(call, session.has_builder, |project, args, mismatch| {
                answer_from_nearest(call, project, args, mismatch)
            })
    }
}

fn answer_from_nearest(
    call: &ToolCall,
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let Some(nearest) = nearest_index_root(&call.project_path) else {
        return handle_grep(project, args, mismatch);
    };
    if nearest.canonicalize().unwrap_or_else(|_| nearest.clone())
        == project
            .root()
            .canonicalize()
            .unwrap_or_else(|_| project.root().to_path_buf())
    {
        return handle_grep(project, args, mismatch);
    }
    if let Some(refusal) = index_root_admission(&call.anchor, &nearest) {
        return ToolResult::text(refusal);
    }
    let handle = match call.projects.open(&nearest) {
        Ok(handle) => handle,
        Err(message) => return error_result(&format!(
            "{message}\nRetry the call once; if it persists, continue without codegraph for this task and pass the message above on to the user."
        )),
    };
    with_indexed_project(handle.as_ref(), |project| handle_grep(project, args, mismatch))
        .unwrap_or_else(|| error_result(&format!(
            "the project at {} is not an indexed project: the server's table was not given open_indexed_project",
            nearest.display()
        )))
}
