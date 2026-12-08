//! `Session::cli_command`: the `codegraph/cliCommand` request.

use super::absolute_param::absolute_param;
use super::not_initialized_error::not_initialized_error;
use super::seed_worktree_index::seed_worktree_index;
use super::Session;
use crate::builder::BuilderFreshSync;
use crate::engine::Engine;
use ::server_core::anchor::{nearest_index_root, resolve_repo_anchor};
use ::server_core::protocol::{CliCommandCall, CliCommandRequest, ErrorCode, FreshSync};
use ::store::location::is_initialized;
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
    /// invalid params ("Unknown CLI command: <name>"). The server picks the index root from `start`: `start`
    /// itself when `startIsRoot` (initialized there or none), else the nearest initialized index at or above it
    /// (`nearest_index_root`). No root is the error named `NOT_INITIALIZED`, naming `start`. When the engine has a
    /// builder, the builder is asked to hold the picked root before the command answers, anchored by the root's own
    /// repository anchor (`resolve_repo_anchor`), as a CLI tool call's is (`seed_worktree_index`; not asked when the
    /// root is already open and held with no rebuild fence), so a first open queues its sync (spec rule 56).
    /// A command that picks its own index (`picks_its_own_index`) skips the server's pick and is never answered
    /// `NOT_INITIALIZED`: the root it picks (`own_index_root`) is held and given to it as any picked root is,
    /// anchored by that root's own repository anchor; when it picks none, the builder is asked for no hold and the
    /// command is given `start` as its root.
    /// The result is the command's `CliCommandAnswer`, given the root, the engine's open-project table and, when
    /// the engine has a builder, a fresh-sync handle that syncs through it.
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
        let index_root = if command.picks_its_own_index() {
            command
                .own_index_root(&request)
                .map_or_else(|| request.start.clone(), |root| held_root(&self.engine, root))
        } else {
            held_root(&self.engine, server_picked_root(&request).ok_or_else(|| not_initialized_error(&request.start))?)
        };
        let call = CliCommandCall {
            request: &request,
            index_root,
            projects: self.engine.projects.clone(),
            fresh_sync: self.engine.builder.clone().map(|builder| Arc::new(BuilderFreshSync::new(builder)) as Arc<dyn FreshSync>),
        };
        serde_json::to_value(command.answer(&call))
            .map_err(|e| (ErrorCode::InternalError, format!("Internal error: {e}"), None))
    }
}

/// `index_root`, after `engine`'s builder is asked to hold it under its own repository anchor
/// (`seed_worktree_index`).
fn held_root(engine: &Engine, index_root: PathBuf) -> PathBuf {
    seed_worktree_index(engine, &index_root, &resolve_repo_anchor(&index_root), Some(&index_root));
    index_root
}

/// The root the server picks for `request`: `start` itself when `startIsRoot` and initialized there, else the
/// nearest initialized index at or above `start`; None when there is none.
fn server_picked_root(request: &CliCommandRequest) -> Option<PathBuf> {
    if request.start_is_root {
        is_initialized(&request.start).then(|| request.start.clone())
    } else {
        nearest_index_root(&request.start)
    }
}
