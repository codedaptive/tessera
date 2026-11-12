//! The fork's default-indexing init flow.

use super::{build_index, effective_home, init_data_dir_notice, offer_watch_fallback, update_index_error_log, with_index_writer};
use crate::index_support::print_index_result;
use crate::index_support::IndexOptions;
use ::cli_support::Glyphs;
use ::cli_support::ServeEnv;
use ::server_core::anchor::unsafe_index_root_reason;
use ::shared::git::canonical_with_missing_tail;
use ::shared::PROGRAM_NAME;
use ::store::location::code_graph_dir_name;
use ::store::location::create_directory;
use ::store::location::database_path;
use ::store::location::has_foreign_db_file;
use ::store::location::has_schemaless_db;
use ::store::location::is_initialized;
use ::store::location::DATABASE_FILENAME;
use ::repo_state::GitVcs;
use ::watcher::WatchProbe;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// New initialization indexes this exact project regardless of `--index`; an initialized project only gets the hook offer.
/// Refusals and directory/indexing I/O errors fail the command; hook-offer errors are ignored.
/// An unsuccessful returned index result is printed without changing the command's exit code.
pub(crate) fn run_init(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    writeln!(out, "Initializing CodeGraph")?;
    let git = GitVcs::default();
    if let Some(reason) = unsafe_index_root_reason(root, effective_home(env).as_deref()).filter(|_| !options.force) {
        writeln!(out, "{} Refusing to initialize in {} — it looks like {reason}.", g.err, root.display())?;
        writeln!(out, "{} Run this inside a specific project directory, or pass --force if you really mean to index everything under it.", g.info)?;
        return Ok(1);
    }
    if is_initialized(root) {
        writeln!(out, "{} Already initialized in {}", g.warn, root.display())?;
        writeln!(out, "{} Use \"{PROGRAM_NAME} index\" to re-index or \"{PROGRAM_NAME} sync\" to update", g.info)?;
        let _ = offer_watch_fallback(root, options.yes, &git, &|r: &Path| git.hooks_dir(r).ok(), &WatchProbe::default(), input, g, out);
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
        writeln!(out, "{} {} is not a SQLite database, so it cannot be rebuilt in place.", g.err, db_path.display())?;
        writeln!(out, "{} Move or delete that file, then run \"{PROGRAM_NAME} init\" again.", g.info)?;
        return Ok(1);
    }
    if has_schemaless_db(root) {
        writeln!(out, "{} Found a {DATABASE_FILENAME} without the codegraph schema in {} (left by an interrupted init?) — rebuilding it.", g.warn, data_dir.display())?;
    }
    create_directory(root)?;
    writeln!(out, "{} Initialized in {}", g.ok, root.display())?;
    if let Some(notice) = init_data_dir_notice(&selected_dir, &code_graph_dir_name()) {
        writeln!(out, "{} {notice}", g.info)?;
    }
    with_index_writer(root, &db_path, "init", || {
        let result = build_index("init", root, &db_path, options.verbose, env, g, out, err)?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        update_index_error_log(&data_dir, &result, now)?;
        print_index_result(&result, true, g, out)
    })?;
    let _ = offer_watch_fallback(root, options.yes, &git, &|r: &Path| git.hooks_dir(r).ok(), &WatchProbe::default(), input, g, out);
    writeln!(out, "Done")?;
    Ok(0)
}
