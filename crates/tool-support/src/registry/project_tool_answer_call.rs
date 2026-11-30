//! `ProjectTool::answer_call`: the shared project admission and answer execution behind `call_with_answer` and
//! `call_with_session_answer`.
use super::{
    not_indexed_text::not_indexed_text, project_tool::ProjectTool,
    refuse_path_argument::refuse_path_argument, refuse_sensitive_path,
};
use crate::checkpoint::{
    append_checkpoint_footer, fresh_asked, fresh_checkpoint, measure_pending, read_checkpoint,
};
use crate::folder::{append_partial_index_sign, is_partial_folder};
use crate::handlers::error_result;
use crate::handlers::focus::SESSION_FOCUS_ARG;
use crate::project::with_indexed_project;
use crate::project::IndexedProject;
use ::repo_state::detect_worktree_index_mismatch;
use ::repo_state::worktree_mismatch_notice;
use ::repo_state::GitVcs;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::anchor::index_root_admission;
use ::server_core::anchor::select_index_root_for_call;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::FreshSync;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::shared::sensitive_path::validate_project_path;
use serde_json::{json, Map, Value};
use std::path::Path;

impl ProjectTool {
    /// In fork order: index-root admission, path checks, sensitive-path refusal, not-indexed guidance or
    /// open, mismatch detection, trusted focus injection, answer, then the successful answer's worktree
    /// notice and its Checkpoint footer. `fresh: true` runs the bounded wait on the open project before the
    /// answer (fork src/mcp/tools.ts:3737-3746), syncing through `fresh_sync` when there is one and only
    /// measuring when there is not. The footer ends the first text item, as the fork's is the last thing
    /// applied to a successful answer (src/mcp/tools.ts:3827); the notice is prepended, so their order in
    /// the code does not change the text. Last, Tessera's own step (S-640 item 2), not the fork's: a successful
    /// answer from a partial folder (`is_partial_folder` on the index root, asked only for a successful answer,
    /// whatever `worktree_notice` says) gets `PARTIAL_INDEX_SIGN` as its own content item after the answer's, so
    /// JSON answers stay valid. Builder presence, the sync handle and captured capabilities come
    /// from typed context, not client-provided lookalike keys in the wire map. A CLI-chosen root
    /// (`cli_index_root`) replaces root selection and skips only the worktree notice: mismatch detection
    /// still runs on that root and the answer still receives the mismatch.
    pub(super) fn answer_call(
        &self,
        call: &ToolCall,
        has_builder: bool,
        fresh_sync: Option<&dyn FreshSync>,
        cli_index_root: Option<&Path>,
        answer: impl FnOnce(
            &IndexedProject,
            &Map<String, Value>,
            Option<&WorktreeIndexMismatch>,
        ) -> ToolResult,
    ) -> Result<ToolResult, String> {
        let root = match cli_index_root {
            Some(root) => Some(root.to_path_buf()),
            None => select_index_root_for_call(&call.project_path, has_builder),
        };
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
        if let Some(message) =
            refuse_sensitive_path(&call.project_path, root.as_deref(), validate_project_path)
        {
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
        let mismatch =
            detect_worktree_index_mismatch(&GitVcs::default(), &call.project_path, &root);
        // Even an empty trusted focus overwrites any client-provided internal key.
        let mut args = call.args.clone();
        args.insert(SESSION_FOCUS_ARG.into(), json!(call.focus));
        let answered = with_indexed_project(handle.as_ref(), |project| {
            let fresh = fresh_asked(&args).then(|| fresh_checkpoint(project, fresh_sync));
            append_checkpoint_footer(
                answer(project, &args, mismatch.as_ref()),
                &args,
                fresh,
                || {
                    read_checkpoint(ProjectHandle::root(project), &GitVcs::default(), || {
                        measure_pending(project)
                    })
                },
            )
        });
        let Some(mut result) = answered else {
            return Err(format!("the project at {} is not an indexed project: the server's table was not given open_indexed_project", root.display()));
        };
        let notice = self.worktree_notice && cli_index_root.is_none();
        if let (true, false, Some(mismatch)) = (notice, result.is_error, &mismatch) {
            if let Some(first) = result.content.first_mut() {
                first.text = format!("{}\n\n{}", worktree_mismatch_notice(mismatch), first.text);
            }
        }
        let partial = !result.is_error && is_partial_folder(&root);
        Ok(append_partial_index_sign(result, partial))
    }
}
