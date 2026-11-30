//! `Tool` methods share admission, then apply grep-mcp.ts `resolveRoot` inside the answer closure;
//! on the CLI's control connection the CLI-chosen index root takes the place of the nearest root.
use super::{grep_tool::GrepTool, handle_grep::handle_grep};
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::anchor::index_root_admission;
use ::server_core::anchor::nearest_index_root;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::shared::sensitive_path::validate_project_path;
use ::tool_support::checkpoint::with_answer_checkpoint_properties;
use ::tool_support::handlers::error_result;
use ::tool_support::project::with_indexed_project;
use ::tool_support::project::IndexedProject;
use ::tool_support::registry::refuse_sensitive_path;
use serde_json::{Map, Value};

impl Tool for GrepTool {
    fn name(&self) -> &str {
        self.project.name
    }

    fn definition(&self) -> Value {
        with_answer_checkpoint_properties((self.project.definition)())
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        self.project
            .call_with_answer(call, false, |project, args, mismatch| {
                answer_from_nearest(call, project, args, mismatch, None, validate_project_path)
            })
    }

    fn call_in_session(
        &self,
        call: &ToolCall,
        session: &SessionCall<'_>,
    ) -> Result<ToolResult, String> {
        self.project
            .call_with_session_answer(call, session, |project, args, mismatch| {
                answer_from_nearest(
                    call,
                    project,
                    args,
                    mismatch,
                    session.cli_index_root,
                    validate_project_path,
                )
            })
    }
}

pub(super) fn answer_from_nearest(
    call: &ToolCall,
    project: &IndexedProject,
    args: &Map<String, Value>,
    mismatch: Option<&WorktreeIndexMismatch>,
    cli_index_root: Option<&std::path::Path>,
    validate: impl Fn(&std::path::Path) -> Option<String>,
) -> ToolResult {
    let nearest = match cli_index_root {
        Some(root) => Some(root.to_path_buf()),
        None => nearest_index_root(&call.project_path),
    };
    // Fork src/extensions/queries/grep/grep-mcp.ts:42-51, :78-79: a refusal of the chosen root
    // (the CLI-chosen root when set, else the nearest root) reached after shared admission is
    // an error with no "Error: " prefix.
    if let Some(message) = refuse_sensitive_path(&call.project_path, nearest.as_deref(), validate) {
        return ToolResult {
            is_error: true,
            ..ToolResult::text(message)
        };
    }
    let Some(nearest) = nearest else {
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
