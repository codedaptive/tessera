//! `Session::release_project`: the `codegraph/releaseProject` request.

use ::server_core::protocol::ErrorCode;
use super::Session;
use serde_json::{json, Value};
use std::path::Path;

impl Session {
    /// The `result` of `codegraph/releaseProject {root}`, or the error to reply with: a missing, non-string or
    /// blank `root` is invalid params ("Missing root"); otherwise the engine lets go of the project at `root`
    /// (`OpenProjects::release`) and the answer is `{"released": true}`, given only once it has, whether or not
    /// the engine held it. As the fork's session: the request is the server's control surface (a CLI asks
    /// before it takes a project's writer lock), not a tool call, so `root` names any project the server may
    /// hold for any session and is not checked against this session's anchor.
    pub(super) fn release_project(
        &self,
        params: Option<&Value>,
    ) -> Result<Value, (ErrorCode, String)> {
        let root = match params.and_then(|p| p.get("root")).and_then(Value::as_str) {
            Some(root) if !root.trim().is_empty() => root,
            _ => return Err((ErrorCode::InvalidParams, "Missing root".to_string())),
        };
        self.engine.projects.release(Path::new(root));
        Ok(json!({"released": true}))
    }
}
