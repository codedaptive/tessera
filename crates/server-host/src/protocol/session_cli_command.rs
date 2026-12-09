//! `Session::cli_command`: the `codegraph/cliCommand` request.

use super::absolute_param::absolute_param;
use super::not_initialized_error::not_initialized_error;
use super::seed_worktree_index_in::seed_worktree_index_in;
use super::Session;
use crate::builder::BuilderFreshSync;
use crate::engine::Engine;
use ::server_core::anchor::{nearest_index_root_in, resolve_repo_anchor};
use ::server_core::projects::folder_key;
use ::server_core::protocol::{CliCommandCall, CliCommandRequest, ErrorCode, FreshSync};
use ::store::location::is_initialized_in;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

impl Session {
    /// The `result` of `codegraph/cliCommand` (a `CliCommandRequest`), or the error to reply with (code, message,
    /// and the `errorName` for `data` when the error has one): a CLI-only command answered by the server (server
    /// spec rule 39, third bullet). A session that is not the codegraph CLI's control connection is refused first,
    /// invalid request ("codegraph/cliCommand is only for the codegraph CLI"), before any param is read. Then each
    /// of `launchDir` and `start`, in that order, must be an absolute path (`absolute_param`); params that are
    /// not a request are invalid params ("Invalid params: <why>"), and a command the registry does not hold is
    /// invalid params ("Unknown CLI command: <name>"). The server picks the index root from `start`, in the data
    /// folder the request names (`folder`, the CLI's raw `CODEGRAPH_DIR`; unset resolves per root as the CLI's
    /// would, never from the server's own environment): `start` itself when `startIsRoot` (initialized there),
    /// else the nearest initialized index at or above it (`nearest_index_root_in`). No root is the error named
    /// `NOT_INITIALIZED`, naming `start`. A command that picks its own index (`picks_its_own_index`) skips that
    /// pick and is never answered `NOT_INITIALIZED`: it is given the root it picks (`own_index_root`), or `start`
    /// when it picks none.
    /// Every builder call works in the request's folder, keyed by `folder_key` at the root (at `start` for a command
    /// that picked none). With a builder, a picked root is held there before the command answers, anchored by the
    /// root's own repository anchor (`seed_worktree_index_in`; not asked when the root is already open and held in
    /// that folder with no rebuild fence), so a first open queues its sync (spec rule 56); a command that picked
    /// none asks no hold. The command's `CliCommandAnswer` is given the root, the engine's open-project table and,
    /// when the engine has a builder, a fresh-sync handle that holds and syncs in that folder.
    pub(super) fn cli_command(
        &self,
        params: Option<&Value>,
    ) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
        if !self.control_client {
            let message = "codegraph/cliCommand is only for the codegraph CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        let unnamed = |(code, message)| (code, message, None);
        absolute_param(params, "launchDir").map_err(unnamed)?;
        absolute_param(params, "start").map_err(unnamed)?;
        let request = serde_json::from_value::<CliCommandRequest>(params.cloned().unwrap_or_default())
            .map_err(|e| (ErrorCode::InvalidParams, format!("Invalid params: {e}"), None))?;
        let Some(command) = self.engine.registry.cli_command(&request.command) else {
            let message = format!("Unknown CLI command: {}", request.command);
            return Err((ErrorCode::InvalidParams, message, None));
        };
        let picked = if command.picks_its_own_index() {
            command.own_index_root(&request)
        } else {
            Some(server_picked_root(&request).ok_or_else(|| not_initialized_error(&request.start))?)
        };
        let key = folder_key(picked.as_deref().unwrap_or(&request.start), request.folder.as_deref());
        let index_root = match picked {
            Some(root) => held_root(&self.engine, root, key.as_deref()),
            None => request.start.clone(),
        };
        let fresh_sync = self.engine.builder.clone().map(|builder| BuilderFreshSync::new_in(builder, key));
        let call = CliCommandCall {
            request: &request,
            index_root,
            projects: self.engine.projects.clone(),
            fresh_sync: fresh_sync.map(|handle| Arc::new(handle) as Arc<dyn FreshSync>),
        };
        serde_json::to_value(command.answer(&call))
            .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
    }
}

/// `index_root`, after `engine`'s builder is asked to hold it in the folder `folder` keys, under its own repository
/// anchor (`seed_worktree_index_in`).
fn held_root(engine: &Engine, index_root: PathBuf, folder: Option<&str>) -> PathBuf {
    seed_worktree_index_in(engine, &index_root, &resolve_repo_anchor(&index_root), Some(&index_root), folder);
    index_root
}

/// The root the server picks for `request`, in the data folder the request names: `start` itself when
/// `startIsRoot` and initialized in that folder there (None otherwise: no walk up); without `startIsRoot`, the
/// nearest index initialized in that folder at or above `start`, None when there is none.
fn server_picked_root(request: &CliCommandRequest) -> Option<PathBuf> {
    let folder = request.folder.as_deref();
    if request.start_is_root {
        is_initialized_in(&request.start, folder).then(|| request.start.clone())
    } else {
        nearest_index_root_in(&request.start, folder)
    }
}
