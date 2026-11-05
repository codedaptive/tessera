//! Shared project admission and answer execution for ordinary tools and trusted session adapters.
use super::{
    not_indexed_text::not_indexed_text, project_tool::ProjectTool,
    refuse_path_argument::refuse_path_argument, refuse_sensitive_path,
};
use crate::server::{
    anchor::{index_root_admission, select_index_root_for_call},
    protocol::{ToolCall, ToolResult},
};
use crate::sync::{
    detect_worktree_index_mismatch, worktree_mismatch_notice, SystemGit, WorktreeIndexMismatch,
};
use crate::tools::{
    handlers::{error_result, focus::SESSION_FOCUS_ARG},
    project::{with_indexed_project, IndexedProject},
    sensitive_path::validate_project_path,
};
use serde_json::{json, Map, Value};

impl ProjectTool {
    /// In fork order: index-root admission, path checks, sensitive-path refusal, not-indexed guidance or
    /// open, mismatch detection, trusted focus injection, answer, then the successful answer's worktree
    /// notice. Builder presence and captured capabilities come from typed context, not client-provided
    /// lookalike keys in the wire map.
    pub(crate) fn call_with_answer(
        &self,
        call: &ToolCall,
        has_builder: bool,
        answer: impl FnOnce(
            &IndexedProject,
            &Map<String, Value>,
            Option<&WorktreeIndexMismatch>,
        ) -> ToolResult,
    ) -> Result<ToolResult, String> {
        let root = select_index_root_for_call(&call.project_path, has_builder);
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
        // Fork src/mcp/tools.ts:3695-3727 runs path checks before getCodeGraph, which selects and
        // refuses at :2735-2736. PathRefusalError uses errorResult (:3843-3844, :10153-10157).
        if let Some(message) = refuse_sensitive_path(
            &call.project_path,
            root.as_deref(),
            validate_project_path,
        ) {
            return Ok(error_result(&message));
        }
        let Some(root) = root else {
            return Ok(ToolResult::text(not_indexed_text(&call.project_path)));
        };
        let handle = match call.projects.open(&root) {
            Ok(handle) => handle,
            Err(message) => return Ok(error_result(&format!(
                "{message}\nRetry the call once; if it persists, continue without codegraph for this task and pass the message above on to the user."
            ))),
        };
        let mismatch = detect_worktree_index_mismatch(&SystemGit, &call.project_path, &root);
        // Even an empty trusted focus overwrites any client-provided internal key.
        let mut args = call.args.clone();
        args.insert(SESSION_FOCUS_ARG.into(), json!(call.focus));
        let answered = with_indexed_project(handle.as_ref(), |project| {
            answer(project, &args, mismatch.as_ref())
        });
        let Some(mut result) = answered else {
            return Err(format!("the project at {} is not an indexed project: the server's table was not given open_indexed_project", root.display()));
        };
        if let (true, false, Some(mismatch)) = (self.worktree_notice, result.is_error, &mismatch) {
            if let Some(first) = result.content.first_mut() {
                first.text = format!("{}\n\n{}", worktree_mismatch_notice(mismatch), first.text);
            }
        }
        Ok(result)
    }
}
