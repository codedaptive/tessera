//! `Session::cli_tool_call`: the `codegraph/cliToolCall` request.

use super::absolute_param::absolute_param;
use super::not_initialized_error::not_initialized_error;
use super::Session;
use ::server_core::anchor::{
    in_servers_folder, is_inside_anchor, nearest_index_root_in, resolve_repo_anchor, RepoAnchor,
};
use ::server_core::protocol::ErrorCode;
use ::shared::git::{canonical_path, resolve_path};
use serde_json::{json, Value};
use std::path::Path;

impl Session {
    /// The `result` of `codegraph/cliToolCall {name, arguments, start, folder?}`, or the error to reply with (code,
    /// message, and the `errorName` for `data` when the error has one): a CLI command's tool call, answered from
    /// the index the server picks from the command's `start` (server spec rule 39, fourth bullet). A session that
    /// is not the codegraph CLI's control connection is refused first, invalid request ("codegraph/cliToolCall is
    /// only for the codegraph CLI"), before any param is read. Then `start` must be an absolute path
    /// (`absolute_param`). The root is the nearest index at or above `start` initialized in the data folder the
    /// optional string `folder` names (the CLI's raw `CODEGRAPH_DIR`; absent resolves per root as the CLI's would,
    /// never from the server's own environment: `nearest_index_root_in`); none, then a start the registry's CLI
    /// index gate finds uncovered (start: the call's absolute `arguments.projectPath`, else the root; the gate is
    /// given the folder), is the error named `NOT_INITIALIZED`. The root stands as the command's launch directory:
    /// an absent `arguments.projectPath` is the root, the call is guarded by `cli_call_anchor`'s anchor (a control
    /// session has none), and the root goes to the seed gate and into the tool's `SessionCall` (`cli_index_root`),
    /// in place of the server's own selection, with the folder (`cli_folder`) alongside. The rest is `tools_call`'s,
    /// whose tools that open an index (`answer_call`, grep) open the root in the call's folder (`cli_folder`;
    /// `call_data_folder` in tool-support); its tool result comes back with one more key, `indexRoot`, the root
    /// picked. A CLI tool call asks the builder only in the server's own folder, so when `in_servers_folder` is false (the
    /// call's folder at the root is not the server's own) the builder is asked for no hold and the tool gets no
    /// fresh-sync handle.
    pub(super) fn cli_tool_call(
        &self,
        params: Option<&Value>,
    ) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
        if !self.control_client {
            let message = "codegraph/cliToolCall is only for the codegraph CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        let unnamed = |(code, message)| (code, message, None);
        let start = absolute_param(params, "start").map_err(unnamed)?;
        let folder = params.and_then(|params| params.get("folder")).and_then(Value::as_str);
        let Some(index_root) = nearest_index_root_in(start, folder) else {
            return Err(not_initialized_error(start));
        };
        let mut params = params.cloned().unwrap_or_default();
        if let Some(arguments) = params.get_mut("arguments").and_then(Value::as_object_mut) {
            arguments.entry("projectPath").or_insert_with(|| json!(index_root));
        }
        let project_path = params["arguments"].get("projectPath").and_then(Value::as_str);
        if let Some(gate) = self.engine.registry.cli_index_gate() {
            let tool = params["name"].as_str().unwrap_or_default();
            let gate_start = project_path.map(Path::new).filter(|path| path.is_absolute()).unwrap_or(&index_root);
            if gate.uncovered(tool, gate_start, &index_root, folder, &self.engine.projects) {
                return Err(not_initialized_error(gate_start));
            }
        }
        let anchor = cli_call_anchor(&index_root, &index_root, project_path);
        let use_builder = in_servers_folder(&index_root, folder);
        let mut result =
            self.tools_call(Some(&params), Some(&anchor), Some(&index_root), folder, use_builder).map_err(unnamed)?;
        if let Some(object) = result.as_object_mut() {
            object.insert("indexRoot".into(), json!(index_root));
        }
        Ok(result)
    }
}

/// The anchor a CLI tool call is guarded by: the repository anchor of `launch_dir`, unless `project_path`
/// (resolved against it) is outside that anchor and at or below `index_root`, as a start in a git repository
/// nested below the root is. The index is the one picked for the command (server spec rule 39), so that call is
/// anchored on `index_root` and what is below it, compared as outside git (canonical paths, no common dir). A
/// path outside both is still refused by the guard, naming the repository anchor's root.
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
