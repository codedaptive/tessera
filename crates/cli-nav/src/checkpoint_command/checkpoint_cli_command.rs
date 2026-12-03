//! `CheckpointCliCommand`: the `checkpoint` command answered in the machine server (server spec rules 39 and 40).

use super::{
    failed::failed, fresh_checkpoint::fresh_checkpoint, parse_checkpoint_args::parse_checkpoint_args,
    print_checkpoint::print_checkpoint, checkpoint_args::CheckpointArgs,
};
use crate::nav_commands::support::warn_rebuild_in_progress;
use ::cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::repo_state::GitVcs;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use ::tool_support::checkpoint::{measure_pending, read_checkpoint, resolve_fresh_timeout_ms, READ_ONLY_SYNC_ERROR};
use ::tool_support::project::{with_indexed_project, IndexedProject};
use std::io::Write;
use std::time::{Duration, Instant};

/// The `checkpoint` command's `CliCommand`, registered under `checkpoint`.
pub struct CheckpointCliCommand;

impl CliCommand for CheckpointCliCommand {
    /// What `checkpoint_command` prints for the request's words, computed on the index at its `index_root`, opened
    /// through the server's table: the warning of a rebuild in progress, then the checkpoint (`print_checkpoint`).
    /// `--fresh` first syncs through `call.fresh_sync` (`fresh_checkpoint`), bounded by the request's
    /// CODEGRAPH_FRESH_TIMEOUT_MS; a server with no builder, or a sync that fails, is the command's failure line,
    /// exit 1. Glyphs are the request's.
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
    let handle = match call.projects.open(&request.index_root) {
        Ok(handle) => handle,
        Err(message) => return failed(&glyphs, err, &message),
    };
    with_indexed_project(handle.as_ref(), |project| print_answer(call, project, &args, &glyphs, out, err))
        .unwrap_or_else(|| {
            let message = format!("the project at {} is not an indexed project", request.index_root.display());
            failed(&glyphs, err, &message)
        })
}

/// The rebuild warning, then the checkpoint, read now or after the `--fresh` wait, printed.
fn print_answer(
    call: &CliCommandCall<'_>,
    project: &IndexedProject,
    args: &CheckpointArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let root = &call.request.index_root;
    if let Err(message) = warn_rebuild_in_progress(root, glyphs, err) {
        return failed(glyphs, err, &message);
    }
    let vcs = GitVcs::default();
    let checkpoint = if args.fresh {
        let Some(fresh_sync) = call.fresh_sync else {
            return failed(glyphs, err, READ_ONLY_SYNC_ERROR);
        };
        let timeout = resolve_fresh_timeout_ms(call.request.env.get("CODEGRAPH_FRESH_TIMEOUT_MS").map(String::as_str));
        let started = Instant::now();
        let waited = fresh_checkpoint(
            root,
            &vcs,
            &mut || measure_pending(project),
            fresh_sync,
            timeout,
            &|| u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            &mut |ms| std::thread::sleep(Duration::from_millis(ms)),
        );
        match waited {
            Ok(checkpoint) => checkpoint,
            Err(why) => return failed(glyphs, err, &why),
        }
    } else {
        read_checkpoint(root, &vcs, || measure_pending(project))
    };
    print_checkpoint(&checkpoint, args, out, err).unwrap_or_else(|message| failed(glyphs, err, &message))
}
