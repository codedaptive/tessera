//! `CheckpointCliCommand`: the `checkpoint` command answered in the machine server (server spec rules 39 and 40).

use super::{
    checkpoint_args::CheckpointArgs, failed::failed, fresh_checkpoint::fresh_checkpoint,
    parse_checkpoint_args::parse_checkpoint_args, print_checkpoint::print_checkpoint,
    resolve_fresh_settle_timeout_ms::resolve_fresh_settle_timeout_ms, settle_fresh_sync::settle_fresh_sync,
};
use crate::nav_commands::support::warn_rebuild_in_progress;
use ::cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::repo_state::GitVcs;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, FreshSyncError};
use ::tool_support::checkpoint::{
    measure_pending, read_checkpoint, resolve_fresh_timeout_ms, AnswerCheckpoint, READ_ONLY_SYNC_ERROR,
};
use ::tool_support::project::{with_indexed_project, IndexedProject};
use std::io::Write;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

/// The `checkpoint` command's `CliCommand`, registered under `checkpoint`.
pub struct CheckpointCliCommand;

impl CliCommand for CheckpointCliCommand {
    /// What `checkpoint_command` prints for the request's words, computed on the index at the call's `index_root`,
    /// opened through the server's table: the warning of a rebuild in progress, then the checkpoint (`print_checkpoint`).
    /// `--fresh` first has `call.fresh_sync` hold the root, then syncs through it (`fresh_checkpoint`), bounded by the request's
    /// CODEGRAPH_FRESH_TIMEOUT_MS; a server with no builder, or a sync that fails, is the command's failure line,
    /// exit 1. A sync still running at that bound is waited for after the checkpoint is printed, up to the
    /// request's CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS (10 minutes by default, at most 1 hour), so the answer waits
    /// too; past it, one stderr line says the sync keeps running in the index builder. Glyphs are the request's.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_checkpoint(call, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

/// Reads the request's glyphs and words, opens its index root and prints the answer; the exit code.
fn answer_checkpoint(call: &CliCommandCall<'_>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let request = call.request;
    let glyphs = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
        Ok(choice) => choice.glyphs(),
        Err(error) => return failed(&ASCII_GLYPHS, err, &format!("invalid glyphs: {error}")),
    };
    let args = match parse_checkpoint_args(&request.args) {
        Ok(args) => args,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    let handle = match call.projects.open(&call.index_root) {
        Ok(handle) => handle,
        Err(message) => return failed(&glyphs, err, &message),
    };
    with_indexed_project(handle.as_ref(), |project| print_answer(call, project, &args, &glyphs, out, err))
        .unwrap_or_else(|| {
            let message = format!("the project at {} is not an indexed project", call.index_root.display());
            failed(&glyphs, err, &message)
        })
}

/// The rebuild warning, then the checkpoint, read now or after the `--fresh` wait, printed; then, when a sync is
/// still running at the `--fresh` bound, the wait for it up to the request's CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS
/// (`settle_fresh_sync`).
fn print_answer(
    call: &CliCommandCall<'_>,
    project: &IndexedProject,
    args: &CheckpointArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let root = &call.index_root;
    if let Err(message) = warn_rebuild_in_progress(root, glyphs, err) {
        return failed(glyphs, err, &message);
    }
    let vcs = GitVcs::default();
    let (checkpoint, settled) = if args.fresh {
        match waited_checkpoint(call, project, &vcs) {
            Ok(waited) => waited,
            Err(why) => return failed(glyphs, err, &why),
        }
    } else {
        (read_checkpoint(root, &vcs, || measure_pending(project)), None)
    };
    let code = print_checkpoint(&checkpoint, args, out, err).unwrap_or_else(|message| failed(glyphs, err, &message));
    if let Some(settled) = settled {
        let cap = resolve_fresh_settle_timeout_ms(call.request.env.get("CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS").map(String::as_str));
        settle_fresh_sync(settled, cap, err);
    }
    code
}

/// The `--fresh` hold and wait through `call.fresh_sync`, bounded by the request's CODEGRAPH_FRESH_TIMEOUT_MS
/// (`fresh_checkpoint`); a call with no fresh-sync handle is `READ_ONLY_SYNC_ERROR`.
fn waited_checkpoint(
    call: &CliCommandCall<'_>,
    project: &IndexedProject,
    vcs: &GitVcs,
) -> Result<(AnswerCheckpoint, Option<Receiver<Result<usize, FreshSyncError>>>), String> {
    let fresh_sync = call.fresh_sync.as_deref().ok_or(READ_ONLY_SYNC_ERROR)?;
    let timeout = resolve_fresh_timeout_ms(call.request.env.get("CODEGRAPH_FRESH_TIMEOUT_MS").map(String::as_str));
    let started = Instant::now();
    fresh_checkpoint(
        &call.index_root,
        vcs,
        &mut || measure_pending(project),
        fresh_sync,
        timeout,
        &|| u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        &mut |ms| std::thread::sleep(Duration::from_millis(ms)),
    )
}
