//! `checkpoint_command`: `checkpoint [path] [--fresh] [-j, --json]` (fork 4fdda779 cli.ts:318-352,
//! runCheckpointCommand; cli.ts:102-132 freshBeforeAnswer).

use super::{
    checkpoint_help::checkpoint_help, count_pending::count_pending, fresh_checkpoint::fresh_checkpoint,
    fresh_outcome::FreshOutcome, mark_in_process::mark_in_process, parse_checkpoint_args::parse_checkpoint_args,
    print_checkpoint::print_checkpoint, race_sync::race_sync, raced_fresh_wait::raced_fresh_wait,
    resolve_fresh_settle_timeout_ms::resolve_fresh_settle_timeout_ms, route_sync::route_sync,
    server_sync_route::server_sync_route, settle_fresh_sync::settle_fresh_sync,
    sync_in_process::sync_in_process,
};
use crate::nav_commands::support::open_nav_project;
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::repo_state::GitVcs;
use ::store::location::is_initialized;
use ::tool_support::checkpoint::{read_checkpoint, resolve_fresh_timeout_ms};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// The fork's `DEFAULT_POLL_MS` (checkpoint.ts:52): the pause between syncs that left files pending.
const POLL_MS: u64 = 250;

/// Prints the checkpoint of the index at the resolved project: text, or one JSON line with `-j`. `--fresh` first
/// syncs until nothing is pending or CODEGRAPH_FRESH_TIMEOUT_MS passes; a `--fresh` that ends not fresh says why
/// (the text's `Note:` line, on `err` with `-j`). After printing, a sync still running at the bound is waited
/// for, up to CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS; past that, one line on `err` says whether it keeps running in
/// the server's builder or in this exiting process. Exit 0 fresh, 3 not fresh, 1 on an argument error, an
/// uninitialized project or a failure; help is 0. Error lines carry the error glyph uncoloured, as the fork's
/// extension commands print them. `--fresh` routes each sync to a running machine server's builder, and syncs in
/// process when no server answers or it does not route the sync; while another writer holds the index's writer
/// lock, it retries until the CODEGRAPH_FRESH_TIMEOUT_MS bound and exits 3 (not fresh).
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
    let ran_in_process = Arc::new(AtomicBool::new(false));
    let (cp, settled) = if args.fresh {
        let outcome = fresh_outcome(&root, &ran_in_process, &mut measure);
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
        settle_fresh_sync(settled, cap, &ran_in_process, err);
    }
    code
}

/// The `--fresh` wait (`raced_fresh_wait`) on the real clock, bounded by CODEGRAPH_FRESH_TIMEOUT_MS: each round
/// routes one sync (`route_sync`) on its own thread, raced against the time left, clearing `ran_in_process`
/// first; the round's fallback to `sync_in_process` sets it.
fn fresh_outcome(
    root: &Path,
    ran_in_process: &Arc<AtomicBool>,
    measure: &mut dyn FnMut() -> Option<usize>,
) -> FreshOutcome {
    let started = Instant::now();
    raced_fresh_wait(
        measure,
        &mut |remaining| {
            let root = root.to_path_buf();
            let ran = Arc::clone(ran_in_process);
            ran.store(false, Ordering::SeqCst);
            race_sync(
                move || route_sync(&root, &server_sync_route, &|root| mark_in_process(&ran, &sync_in_process, root)),
                remaining,
            )
        },
        resolve_fresh_timeout_ms(std::env::var("CODEGRAPH_FRESH_TIMEOUT_MS").ok().as_deref()),
        POLL_MS,
        &|| u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        &mut |ms| thread::sleep(Duration::from_millis(ms)),
    )
}

/// `<err glyph> Checkpoint failed: <message>` on `err`; exit 1.
fn failed(glyphs: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(err, "{} Checkpoint failed: {message}", glyphs.err);
    1
}
