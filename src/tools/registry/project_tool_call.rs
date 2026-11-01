//! `ProjectTool` as the server's `Tool`: the fork's `execute` around a handler.

use serde_json::{json, Value};

use crate::server::anchor::index_root_admission;
use crate::server::protocol::{Tool, ToolCall, ToolResult};
use crate::sync::{detect_worktree_index_mismatch, worktree_mismatch_notice, SystemGit};
use crate::tools::handlers::error_result;
use crate::tools::handlers::focus::SESSION_FOCUS_ARG;
use crate::tools::project::with_indexed_project;

use super::nearest_index_root::nearest_index_root;
use super::not_indexed_text::not_indexed_text;
use super::project_tool::ProjectTool;
use super::refuse_path_argument::refuse_path_argument;

impl Tool for ProjectTool {
    fn name(&self) -> &str {
        self.name
    }

    fn definition(&self) -> Value {
        (self.definition)()
    }

    /// In the fork's order: the index root (`nearest_index_root`) and the session's admission of it
    /// (`index_root_admission`); the `path` and `pattern` checks; no index is the fork's not-indexed text; the
    /// project from the server's table (`OpenProjects::open`, whose refusal is the fork's database-open failure);
    /// the worktree mismatch; the handler; the mismatch notice before a successful answer. `Err` only for a handle
    /// that is not an `IndexedProject` (the table was given another opener), which no answer can mend.
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        let root = nearest_index_root(&call.project_path);
        if let Some(refusal) = root
            .as_deref()
            .and_then(|r| index_root_admission(&call.anchor, r))
        {
            return Ok(ToolResult::text(refusal));
        }
        for name in ["path", "pattern"] {
            if let Some(refused) = refuse_path_argument(&call.args, name) {
                return Ok(refused);
            }
        }
        let Some(root) = root else {
            return Ok(ToolResult::text(not_indexed_text(&call.project_path)));
        };
        let handle = match call.projects.open(&root) {
            Ok(handle) => handle,
            Err(message) => return Ok(open_failure(&message)),
        };
        let mismatch = detect_worktree_index_mismatch(&SystemGit, &call.project_path, &root);
        // Keep session state call-local and overwrite even an empty focus: arguments cannot forge it.
        let mut args = call.args.clone();
        args.insert(SESSION_FOCUS_ARG.into(), json!(call.focus));
        let answered = with_indexed_project(handle.as_ref(), |project| {
            (self.answer)(project, &args, mismatch.as_ref())
        });
        let Some(mut result) = answered else {
            return Err(format!(
                "the project at {} is not an indexed project: the server's table was not given open_indexed_project",
                root.display()
            ));
        };
        if let (true, false, Some(mismatch)) = (self.worktree_notice, result.is_error, &mismatch) {
            if let Some(first) = result.content.first_mut() {
                first.text = format!("{}\n\n{}", worktree_mismatch_notice(mismatch), first.text);
            }
        }
        Ok(result)
    }
}

/// The fork's `databaseOpenFailureText`, as an error: the opener's message and what to do about it.
fn open_failure(message: &str) -> ToolResult {
    error_result(&format!(
        "{message}\nRetry the call once; if it persists, continue without codegraph for this task and pass the \
         message above on to the user."
    ))
}
