//! The fork's default-indexing init flow.

use ::cli_support::effective_home;
use super::{build_index, foreign_db_remedy, init_data_dir_notice, offer_watch_fallback, update_index_error_log, with_index_writer};
use crate::index_support::print_index_result;
use crate::index_support::{IndexOptions, LogStyle};
use ::cli_support::{clack_intro, clack_log, clack_outro, ClackLevel, Glyphs};
use ::cli_support::ServeEnv;
use ::shared::unsafe_index_root_reason;
use ::shared::git::canonical_with_missing_tail;
use ::shared::PROGRAM_NAME;
use ::store::location::code_graph_dir_name;
use ::store::location::create_directory;
use ::store::location::database_path;
use ::store::location::has_foreign_db_file;
use ::store::location::has_key_refused_db_file;
use ::store::location::has_schemaless_db;
use ::store::location::is_initialized;
use ::store::location::DATABASE_FILENAME;
use ::repo_state::GitVcs;
use ::watcher::WatchProbe;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// New initialization indexes this exact project regardless of `--index`; an initialized project only gets the hook offer.
/// Prints in clack's frame as the fork does: the intro first, each message a clack log line, the build's progress
/// (phase lines, or timestamped lines under `--verbose`), and an outro: "Done" after a build, empty after each early return.
/// Refusals and directory/indexing I/O errors fail the command; hook-offer errors are ignored.
/// An unsuccessful returned index result is printed without changing the command's exit code.
pub(crate) fn run_init(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    clack_intro("Initializing CodeGraph", g, out)?;
    let git = GitVcs::default();
    if let Some(reason) = unsafe_index_root_reason(root, effective_home(env).as_deref()).filter(|_| !options.force) {
        clack_log(ClackLevel::Error, &format!("Refusing to initialize in {} — it looks like {reason}.", root.display()), g, out)?;
        clack_log(ClackLevel::Info, "Run this inside a specific project directory, or pass --force if you really mean to index everything under it.", g, out)?;
        clack_outro("", g, out)?;
        return Ok(1);
    }
    if is_initialized(root) {
        clack_log(ClackLevel::Warn, &format!("Already initialized in {}", root.display()), g, out)?;
        clack_log(ClackLevel::Info, &format!("Use \"{PROGRAM_NAME} index\" to re-index or \"{PROGRAM_NAME} sync\" to update"), g, out)?;
        let _ = offer_watch_fallback(root, options.yes, &git, &|r: &Path| git.hooks_dir(r).ok(), &WatchProbe::default(), input, g, out);
        clack_outro("", g, out)?;
        return Ok(0);
    }
    // Pin writes to the physical target; a symlink target's name must not imply a WSL directory choice.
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
    if has_schemaless_db(root) {
        clack_log(ClackLevel::Warn, &format!("Found a {DATABASE_FILENAME} without the codegraph schema in {} (left by an interrupted init?) — rebuilding it.", data_dir.display()), g, out)?;
    }
    create_directory(root)?;
    clack_log(ClackLevel::Success, &format!("Initialized in {}", root.display()), g, out)?;
    if let Some(notice) = init_data_dir_notice(&selected_dir, &code_graph_dir_name()) {
        clack_log(ClackLevel::Info, &notice, g, out)?;
    }
    with_index_writer(root, &db_path, "init", || {
        let result = build_index("init", root, &db_path, options.verbose, true, env, g, out, err)?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        update_index_error_log(&data_dir, &result, now)?;
        print_index_result(&result, true, LogStyle::Clack, g, out)
    })?;
    let _ = offer_watch_fallback(root, options.yes, &git, &|r: &Path| git.hooks_dir(r).ok(), &WatchProbe::default(), input, g, out);
    clack_outro("Done", g, out)?;
    Ok(0)
}
