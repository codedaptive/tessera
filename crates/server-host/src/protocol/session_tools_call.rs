//! `Session::tools_call`: the one dispatch of an MCP `tools/call`.

use super::seed_worktree_index::seed_worktree_index;
use ::server_core::protocol::ErrorCode;
use super::Session;
use crate::builder::BuilderFreshSync;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::server_core::anchor::session_call_guard;
use serde_json::{Map, Value};

/// The fork's internal session-argument keys. Trusted scope and state travel separately on `ToolCall` and
/// `SessionCall`; removing these keys prevents a tool from mistaking a wire value for session context.
const SESSION_ARGS: [&str; 3] = ["__cgSessionFocus", "__cgSessionTools", "_cgExploreSession"];

impl Session {
    /// The `result` of one `tools/call`, or the JSON-RPC error to reply with. As the fork's
    /// `dispatchToolCall`, each step before any tool runs: a missing or blank tool name, then a name the
    /// registry does not hold, are invalid params; then the session's call guard (required `projectPath`
    /// inside the repo anchor) answers with its success-shaped text when it refuses; then a tool the session's
    /// allowlist does not let through is answered with its refusal as an error. Only then does the engine's
    /// builder gate run: a call may need ensure or lifecycle guidance; eligible cached indexes can avoid IPC
    /// after disk, rebuild and repository-boundary checks; a selected index the anchor refuses is not ensured,
    /// and the tool answers. The tool runs only if the gate has no note, with the guard's path, session scope
    /// and a borrowed `SessionCall` with opaque state, builder presence, this session's allowlist and, when the
    /// engine has a builder, a fresh-sync handle that syncs through it.
    pub(super) fn tools_call(&self, params: Option<&Value>) -> Result<Value, (ErrorCode, String)> {
        let params = params.and_then(Value::as_object);
        let name = match params.and_then(|p| p.get("name")).and_then(Value::as_str) {
            Some(name) if !name.trim().is_empty() => name,
            _ => return Err((ErrorCode::InvalidParams, "Missing tool name".to_string())),
        };
        let Some(tool) = self.engine.registry.get(name) else {
            return Err((ErrorCode::InvalidParams, format!("Unknown tool: {name}")));
        };
        let mut args: Map<String, Value> = params
            .and_then(|p| p.get("arguments"))
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        for key in SESSION_ARGS {
            args.remove(key);
        }
        // The guard gives a path only for a session with an anchor, so `(Ok, None)` does not occur; it is
        // answered as an internal error rather than left to a panic.
        let answer = match (
            session_call_guard(&args, self.anchor.as_ref()),
            &self.anchor,
        ) {
            (Err(text), _) => ToolResult::text(text),
            (Ok(_), None) => {
                let fault = "Internal error: the call guard passed a session with no anchor";
                return Err((ErrorCode::InternalError, fault.to_string()));
            }
            (Ok(_), Some(_)) if !self.allowlist.is_callable(name) => ToolResult {
                is_error: true,
                ..ToolResult::text(self.allowlist.refusal(name))
            },
            (Ok(project_path), Some(anchor)) => {
                let anchor = anchor.clone();
                let spelled = project_path.to_string_lossy().into_owned();
                args.insert("projectPath".to_string(), Value::String(spelled));
                if let Some(note) = seed_worktree_index(&self.engine, &project_path, &anchor) {
                    ToolResult::text(note)
                } else {
                    let call = ToolCall {
                        project_path,
                        focus: self.focus.clone(),
                        args,
                        anchor,
                        projects: self.engine.projects.clone(),
                    };
                    let fresh_sync = self.engine.builder.as_deref().map(BuilderFreshSync::new);
                    let session =
                        SessionCall::new(&self.session_state, self.engine.builder.is_some(), &self.allowlist);
                    let session = match &fresh_sync {
                        Some(handle) => session.with_fresh_sync(handle),
                        None => session,
                    };
                    tool.call_in_session(&call, &session)
                        .map_err(|m| (ErrorCode::InternalError, format!("Internal error: {m}")))?
                }
            }
        };
        serde_json::to_value(answer)
            .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}")))
    }
}
