//! `status_command`: the fork's `status [path]` command (codegraph.ts:1198-1487 at `4fdda779`), without its `--strict`.

use super::open_status_project::open_status_project;
use super::parse_status_args::parse_status_args;
use super::read_status_facts::read_status_facts;
use super::render_not_initialized::render_not_initialized;
use super::render_status_json::render_status_json;
use super::render_status_text::render_status_text;
use super::status_args::StatusArgs;
use super::status_facts::StatusFacts;
use super::with_index_facts::with_index_facts;
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::extract_base::EXTRACTION_VERSION;
use ::index::read_index_status_facts;
use ::host_lock::writer::is_rebuild_in_progress;
use ::repo_state::{count_changes_since_index, detect_worktree_index_mismatch, GitVcs};
use ::server_core::projects::ProjectHandle;
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use ::store::location::{code_graph_dir, is_initialized};
use ::store::{StoreError, WAL_HEAL_THRESHOLD_BYTES};
use ::tool_support::project::stat_index;
use ::watcher::project_scan_config;
use std::io::Write;
use std::path::Path;

/// Runs `status` from `cwd`: help (`-h`/`--help` before `--`) on `out`; a parse error on `err` with exit 1; for the
/// project the path resolves to (the nearest initialized ancestor), the not-initialized answer or the statistics,
/// as text or with `-j` one JSON line, exit 0. A failure to open or read the index, or to write the report, is the fork's red
/// `Failed to get status: <message>` on `err`, exit 1.
pub fn status_command(args: &[String], cwd: &Path, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if args.iter().take_while(|a| a.as_str() != "--").any(|a| a == "--help" || a == "-h") {
        let help = format!(
            "Usage: {PROGRAM_NAME} status [options] [path]\n\nShow index status and statistics\n\nOptions:\n  \
             -j, --json  Output as JSON\n  -h, --help  display help for command\n"
        );
        return i32::from(write!(out, "{help}").is_err());
    }
    let args = match parse_status_args(args) {
        Ok(args) => args,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        },
    };
    match run_status(&args, cwd, g, out) {
        Ok(()) => 0,
        Err(message) => {
            let _ = writeln!(err, "{} Failed to get status: {message}", g.colors.paint(g.colors.red, g.err));
            1
        },
    }
}

/// The fork's resolution: the index is the nearest initialized ancestor of the path, and the worktree mismatch is
/// judged from the path as given, before that walk. Opens the index once (`open_status_project`), takes the sizes,
/// the changes since the index (the fork's unbounded `getChangedFiles`), the sidecar, rebuild lock and the extraction version,
/// then has `read_status_facts` fill the graph statistics from the open store and `with_index_facts` fold in the
/// index's status facts (`read_index_status_facts`: build stamps, state, re-index advice, framework changes, health).
/// A store error is its Display text.
fn run_status(args: &StatusArgs, cwd: &Path, g: &Glyphs, out: &mut dyn Write) -> Result<(), String> {
    let project_path = resolve_project_path(args.path.as_deref(), cwd);
    if !is_initialized(&project_path) {
        return render_not_initialized(&project_path, &code_graph_dir(&project_path), args.json, g, out)
            .map_err(|e| e.to_string());
    }
    let start = resolve_path(cwd, Path::new(args.path.as_deref().filter(|p| !p.is_empty()).unwrap_or(".")));
    let mismatch = detect_worktree_index_mismatch(&GitVcs::default(), &start, &project_path);
    let project = open_status_project(&project_path)?;
    let read = || -> Result<StatusFacts, StoreError> {
        let store = project.graph().store();
        let facts = StatusFacts {
            index_path: code_graph_dir(&project_path),
            db_bytes: stat_index(project.db_path()).db_bytes,
            wal_bytes: store.wal_size_bytes(),
            wal_heal_threshold: *WAL_HEAL_THRESHOLD_BYTES,
            changes: count_changes_since_index(project.root(), store, &project_scan_config(project.root(), None))?,
            search_sidecar: matches!(project.search().as_deref(), Ok(Some(_))),
            rebuild_in_progress: is_rebuild_in_progress(&project_path),
            mismatch,
            current_extraction_version: EXTRACTION_VERSION,
            version: env!("CARGO_PKG_VERSION").to_string(),
            project_path: project_path.clone(),
            ..Default::default()
        };
        let facts = read_status_facts(store, facts)?;
        Ok(with_index_facts(facts, read_index_status_facts(store, project.root())?))
    };
    let facts = read().map_err(|e| e.to_string())?;
    let written = if args.json {
        writeln!(out, "{}", render_status_json(&facts))
    } else {
        render_status_text(&facts, g, out)
    };
    written.map_err(|e| e.to_string())
}
