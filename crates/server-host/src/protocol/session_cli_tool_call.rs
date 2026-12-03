//! `Session::cli_tool_call`: the `codegraph/cliToolCall` request.

use super::absolute_param::absolute_param;
use super::not_initialized_error::not_initialized_error;
use super::Session;
use ::server_core::anchor::{is_inside_anchor, resolve_repo_anchor, RepoAnchor};
use ::server_core::protocol::ErrorCode;
use ::shared::git::{canonical_path, resolve_path};
use ::store::location::is_initialized;
use serde_json::Value;
use std::path::Path;

impl Session {
    /// The `result` of `codegraph/cliToolCall {name, arguments, launchDir, indexRoot}`, or the error to reply
    /// with (code, message, and the `errorName` for `data` when the error has one): a CLI command's tool call, for
    /// the index the command picked (server spec rule 39, fourth bullet). A session that is not the codegraph
    /// CLI's control connection is refused first, invalid request ("codegraph/cliToolCall is only for the
    /// codegraph CLI"), before any param is read. Then each of `launchDir` and `indexRoot`, in that order, must
    /// be an absolute path (`absolute_param`). An `indexRoot` holding no initialized index, then a start the
    /// registry's CLI index gate finds uncovered (start: the call's absolute `arguments.projectPath`, else
    /// `launchDir`), is the error named `NOT_INITIALIZED`. A control session has no anchor, so the call is
    /// guarded by `cli_call_anchor`'s; `indexRoot` goes to the seed gate and into the tool's `SessionCall`
    /// (`cli_index_root`), in place of the server's own selection. The rest is `tools_call`'s.
    pub(super) fn cli_tool_call(
        &self,
        params: Option<&Value>,
    ) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
        if !self.control_client {
            let message = "codegraph/cliToolCall is only for the codegraph CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        let unnamed = |(code, message)| (code, message, None);
        let launch_dir = absolute_param(params, "launchDir").map_err(unnamed)?;
        let index_root = absolute_param(params, "indexRoot").map_err(unnamed)?;
        if !is_initialized(index_root) {
            return Err(not_initialized_error(index_root));
        }
        if let Some(gate) = self.engine.registry.cli_index_gate() {
            let tool = params.and_then(|p| p.get("name")).and_then(Value::as_str).unwrap_or_default();
            let start = params
                .and_then(|p| p["arguments"].get("projectPath"))
                .and_then(Value::as_str)
                .map(Path::new)
                .filter(|path| path.is_absolute())
                .unwrap_or(launch_dir);
            if gate.uncovered(tool, start, index_root, &self.engine.projects) {
                return Err(not_initialized_error(start));
            }
        }
        let project_path = params.and_then(|p| p["arguments"].get("projectPath")).and_then(Value::as_str);
        let anchor = cli_call_anchor(launch_dir, index_root, project_path);
        self.tools_call(params, Some(&anchor), Some(index_root)).map_err(unnamed)
    }
}

/// The anchor a CLI tool call is guarded by: the repository anchor of `launch_dir`, unless `project_path`
/// (resolved against it) is outside that anchor and at or below `index_root`, as a start in a git repository
/// nested below the root is. The index is the CLI's choice (server spec rule 39), so that call is anchored on
/// `index_root` and what is below it, compared as outside git (canonical paths, no common dir). A path outside
/// both is still refused by the guard, naming the repository anchor's root.
fn cli_call_anchor(launch_dir: &Path, index_root: &Path, project_path: Option<&str>) -> RepoAnchor {
    let anchor = resolve_repo_anchor(launch_dir);
    let Some(given) = project_path else {
        return anchor;
    };
    let resolved = resolve_path(&anchor.launch_dir, Path::new(given));
    let index_anchor = RepoAnchor {
        launch_dir: anchor.launch_dir.clone(),
        root: canonical_path(index_root),
        common_dir: None,
    };
    if !is_inside_anchor(&anchor, &resolved) && is_inside_anchor(&index_anchor, &resolved) {
        return index_anchor;
    }
    anchor
}
