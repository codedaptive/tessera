//! The fork's default-indexing init flow: the machine server's builder makes the data folder and builds the index;
//! the CLI asks and prints (server spec rule 40).

use ::cli_support::effective_home;
use super::{foreign_db_remedy, init_data_dir_notice, offer_watch_fallback};
use crate::index_support::{index_result_from_build_answer, print_index_result};
use crate::index_support::{IndexOptions, LogStyle};
use ::builder::{BuildAnswer, InitAnswer};
use ::cli_support::{cli_data_folder, clack_intro, clack_log, clack_outro, ClackLevel, Glyphs};
use ::cli_support::ServeEnv;
use ::server_host::control::{request_project_init, ControlFailure};
use ::shared::unsafe_index_root_reason;
use ::shared::git::canonical_with_missing_tail;
use ::shared::PROGRAM_NAME;
use ::store::location::code_graph_dir_name;
use ::store::location::database_path;
use ::store::location::has_foreign_db_file;
use ::store::location::has_key_refused_db_file;
use ::store::location::DATABASE_FILENAME;
use ::repo_state::GitVcs;
use ::watcher::WatchProbe;
use std::io::{self, BufRead, Write};
use std::path::Path;

/// Refuses an unsafe root (unless `--force`) and a data folder holding a file that is not a SQLite database, then
/// asks the machine server's builder to initialize `root` (`request_project_init`), which indexes this exact
/// project regardless of `--index`. An already initialized project only gets the hook offer. Prints in clack's
/// frame as the fork does: the intro first, each message a clack log line, and an outro: "Done" after a build,
/// empty after each early return. The build runs in the builder, so no progress lines print while it runs; its
/// warnings go to `err`. Refusals and a failed request (the dispatcher prints it) fail the command; hook-offer
/// errors are ignored. An unsuccessful build is printed without changing the command's exit code.
pub(crate) fn run_init(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    clack_intro("Initializing CodeGraph", g, out)?;
    if let Some(reason) = unsafe_index_root_reason(root, effective_home(env).as_deref()).filter(|_| !options.force) {
        clack_log(ClackLevel::Error, &format!("Refusing to initialize in {} — it looks like {reason}.", root.display()), g, out)?;
        clack_log(ClackLevel::Info, "Run this inside a specific project directory, or pass --force if you really mean to index everything under it.", g, out)?;
        clack_outro("", g, out)?;
        return Ok(1);
    }
    // The paths the messages name are the physical target's; a symlink target's name must not imply a WSL directory choice.
    let selected_db_path = database_path(root);
    let db_path = canonical_with_missing_tail(&selected_db_path);
    let mut selected_dir = selected_db_path;
    selected_dir.pop();
    let mut data_dir = db_path.clone();
    data_dir.pop();
    if has_foreign_db_file(root) {
        clack_log(ClackLevel::Error, &format!("{} is not a SQLite database, so it cannot be rebuilt in place.", db_path.display()), g, out)?;
        clack_log(ClackLevel::Info, &foreign_db_remedy(&data_dir, has_key_refused_db_file(root)), g, out)?;
        clack_outro("", g, out)?;
        return Ok(1);
    }
    let state = env.state_dir_for_serve(err).map_err(io::Error::other)?;
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    let (build, schemaless_rebuilt) = match request_project_init(&state, root, folder.as_deref(), true) {
        Ok(InitAnswer::Built { build, schemaless_rebuilt }) => (build, schemaless_rebuilt),
        Ok(InitAnswer::AlreadyInitialized { .. }) => {
            clack_log(ClackLevel::Warn, &format!("Already initialized in {}", root.display()), g, out)?;
            clack_log(ClackLevel::Info, &format!("Use \"{PROGRAM_NAME} index\" to re-index or \"{PROGRAM_NAME} sync\" to update"), g, out)?;
            offer_hooks(root, options, input, g, out);
            clack_outro("", g, out)?;
            return Ok(0);
        }
        Err(ControlFailure::Failed(message)) => return Err(io::Error::other(message)),
        Err(ControlFailure::NotInitialized) => return Err(io::Error::other("the CodeGraph server answered that the root it was asked to initialize is not initialized")),
    };
    if schemaless_rebuilt {
        clack_log(ClackLevel::Warn, &format!("Found a {DATABASE_FILENAME} without the codegraph schema in {} (left by an interrupted init?) — rebuilding it.", data_dir.display()), g, out)?;
    }
    report_build(root, &selected_dir, &build, g, out, err)?;
    offer_hooks(root, options, input, g, out);
    clack_outro("Done", g, out)?;
    Ok(0)
}

/// The "Initialized in" line, the data-folder notice, the builder's warnings on `err`, and the build's summary.
fn report_build(
    root: &Path, selected_dir: &Path, build: &BuildAnswer, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<()> {
    clack_log(ClackLevel::Success, &format!("Initialized in {}", root.display()), g, out)?;
    if let Some(notice) = init_data_dir_notice(selected_dir, &code_graph_dir_name()) {
        clack_log(ClackLevel::Info, &notice, g, out)?;
    }
    for warning in &build.warnings {
        writeln!(err, "{} {warning}", g.warn)?;
    }
    print_index_result(&index_result_from_build_answer(build), true, LogStyle::Clack, g, out)
}

/// The git sync-hook offer; its failures are ignored, as the fork ignores them.
fn offer_hooks(root: &Path, options: &IndexOptions, input: &mut dyn BufRead, g: &Glyphs, out: &mut dyn Write) {
    let git = GitVcs::default();
    let _ = offer_watch_fallback(root, options.yes, &git, &|r: &Path| git.hooks_dir(r).ok(), &WatchProbe::default(), input, g, out);
}
