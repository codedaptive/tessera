//! `checkpoint_command`: `checkpoint [path] [--fresh] [-j, --json]` (fork 4fdda779 cli.ts:318-354,
//! runCheckpointCommand; cli.ts:102-136 freshBeforeAnswer; cli.ts:225-228 writeNotFreshNote).

use super::{
    checkpoint_args::CheckpointArgs, checkpoint_help::checkpoint_help, count_pending::count_pending,
    format_checkpoint_json::format_checkpoint_json, fresh_checkpoint::fresh_checkpoint, fresh_outcome::FreshOutcome,
    parse_checkpoint_args::parse_checkpoint_args, race_sync::race_sync,
    resolve_fresh_settle_timeout_ms::resolve_fresh_settle_timeout_ms,
    resolve_fresh_timeout_ms::resolve_fresh_timeout_ms, settle_fresh_sync::settle_fresh_sync,
    sync_in_process::sync_in_process, wait_for_fresh::wait_for_fresh,
};
use crate::nav_commands::support::open_nav_project;
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::repo_state::GitVcs;
use ::store::location::is_initialized;
use ::tool_support::checkpoint::{format_checkpoint_text, read_checkpoint, AnswerCheckpoint};
use std::io::Write;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

/// The fork's `DEFAULT_POLL_MS` (checkpoint.ts:52): the pause between syncs that left files pending.
const POLL_MS: u64 = 250;
/// The fork's `EXIT_NOT_FRESH`: files still pending, or the count unknown.
const EXIT_NOT_FRESH: i32 = 3;

/// Prints the checkpoint of the index at the resolved project: text, or one JSON line with `-j`. `--fresh` first
/// syncs in process until nothing is pending or CODEGRAPH_FRESH_TIMEOUT_MS passes; a `--fresh` that ends not fresh
/// says why (the text's `Note:` line, on `err` with `-j`). After printing, a sync still running at the bound is
/// waited for, up to CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS. Exit 0 fresh, 3 not fresh, 1 on an argument error, an
/// uninitialized project or a failure; help is 0. Error lines carry the error glyph uncoloured, as the fork's
/// extension commands print them.
pub fn checkpoint_command(
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let args = match parse_checkpoint_args(args) {
        Ok(args) => args,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if args.help {
        return match write!(out, "{}", checkpoint_help()) {
            Ok(()) => 0,
            Err(error) => failed(glyphs, err, &error.to_string()),
        };
    }
    let root = resolve_project_path(args.path.as_deref(), cwd);
    if !is_initialized(&root) {
        let _ = writeln!(err, "{} CodeGraph not initialized in {}", glyphs.err, root.display());
        return 1;
    }
    let project = match open_nav_project(&root, glyphs, err) {
        Ok(project) => project,
        Err(message) => return failed(glyphs, err, &message),
    };
    let mut measure = || count_pending(&root, project.graph().store());
    let (cp, settled) = if args.fresh {
        let outcome = fresh_outcome(&root, &mut measure);
        (fresh_checkpoint(&root, &GitVcs::default(), &outcome), outcome.settled)
    } else {
        (read_checkpoint(&root, &GitVcs::default(), measure), None)
    };
    let code = project
        .close()
        .and_then(|()| print_checkpoint(&cp, &args, out, err))
        .unwrap_or_else(|message| failed(glyphs, err, &message));
    if let Some(settled) = settled {
        let cap = resolve_fresh_settle_timeout_ms(std::env::var("CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS").ok().as_deref());
        settle_fresh_sync(settled, cap, err);
    }
    code
}

/// The `--fresh` wait on the real clock: each round syncs in process on its own thread.
fn fresh_outcome(root: &Path, measure: &mut dyn FnMut() -> Option<usize>) -> FreshOutcome {
    let started = Instant::now();
    wait_for_fresh(
        measure,
        &mut |remaining| {
            let root = root.to_path_buf();
            race_sync(move || sync_in_process(&root), remaining)
        },
        resolve_fresh_timeout_ms(std::env::var("CODEGRAPH_FRESH_TIMEOUT_MS").ok().as_deref()),
        POLL_MS,
        &|| u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        &mut |ms| thread::sleep(Duration::from_millis(ms)),
    )
}

/// Writes the checkpoint and returns the exit status it means.
fn print_checkpoint(
    cp: &AnswerCheckpoint,
    args: &CheckpointArgs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let text = format_checkpoint_text(cp);
    let written = if args.json {
        writeln!(out, "{}", format_checkpoint_json(cp)).and_then(|()| match text.lines().nth(1) {
            Some(note) if args.fresh && !cp.fresh => writeln!(err, "{note}"),
            _ => Ok(()),
        })
    } else {
        writeln!(out, "{text}")
    };
    written.map_err(|error| error.to_string())?;
    Ok(if cp.fresh { 0 } else { EXIT_NOT_FRESH })
}

/// `<err glyph> Checkpoint failed: <message>` on `err`; exit 1.
fn failed(glyphs: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(err, "{} Checkpoint failed: {message}", glyphs.err);
    1
}
