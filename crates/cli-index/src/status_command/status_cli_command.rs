//! `StatusCliCommand`: the `status` command answered in the machine server (server spec rule 39).

use super::parse_status_args::parse_status_args;
use super::read_status_facts::read_status_facts;
use super::render_status_json::render_status_json;
use super::render_status_text::render_status_text;
use super::status_facts::StatusFacts;
use super::with_index_facts::with_index_facts;
use ::cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::extract_base::EXTRACTION_VERSION;
use ::host_lock::writer::is_rebuild_in_progress;
use ::index::read_index_status_facts;
use ::repo_state::{count_changes_since_index, detect_worktree_index_mismatch, GitVcs, WorktreeIndexMismatch};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use ::store::location::code_graph_dir;
use ::store::{StoreError, WAL_HEAL_THRESHOLD_BYTES};
use ::tool_support::project::{stat_index, with_indexed_project, IndexedProject};
use ::watcher::project_scan_config;
use std::io::Write;
use std::path::Path;

/// The `status` command's `CliCommand`, registered under `status`.
pub struct StatusCliCommand;

impl CliCommand for StatusCliCommand {
    /// What `status_command` prints for the request's words, computed on the index at the call's `index_root` (the
    /// nearest initialized ancestor of the request's start, which the server picked), opened through the server's
    /// table: the statistics as text, or with `-j` one JSON line, exit 0. The worktree mismatch is judged from the
    /// request's start; `indexPath` is the index folder under the server's own `CODEGRAPH_DIR`, the folder it read.
    /// A parse error is its message on stderr, exit 1; a failure to read the glyphs, open or read the index, or write
    /// the report is `<err glyph> Failed to get status: <message>` on stderr, exit 1. Glyphs are the request's.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_status(call, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

/// Reads the request's glyphs and words, opens the index root and prints the report; the exit code.
fn answer_status(call: &CliCommandCall<'_>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let request = call.request;
    let g = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
        Ok(choice) => choice.glyphs(),
        Err(error) => return failed(&ASCII_GLYPHS, err, &format!("invalid glyphs: {error}")),
    };
    let args = match parse_status_args(&request.args) {
        Ok(args) => args,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    let project_path = &call.index_root;
    let mismatch = detect_worktree_index_mismatch(&GitVcs::default(), &request.start, project_path);
    let facts = call.projects.open(project_path).and_then(|handle| {
        with_indexed_project(handle.as_ref(), |project| read_facts(project, project_path, mismatch))
            .unwrap_or_else(|| Err(format!("the project at {} is not an indexed project", project_path.display())))
    });
    let written = facts.and_then(|facts| {
        let written = if args.json { writeln!(out, "{}", render_status_json(&facts)) } else { render_status_text(&facts, &g, out) };
        written.map_err(|e| e.to_string())
    });
    match written {
        Ok(()) => 0,
        Err(message) => failed(&g, err, &message),
    }
}

/// The status of the open index at `project_path`: its sizes, the changes since the index (the fork's unbounded
/// `getChangedFiles`), the sidecar, rebuild lock and extraction version, then the graph statistics
/// (`read_status_facts`) and the index's status facts (`read_index_status_facts`: build stamps, state, re-index
/// advice, framework changes, health). A store error is its Display text.
fn read_facts(
    project: &IndexedProject,
    project_path: &Path,
    mismatch: Option<WorktreeIndexMismatch>,
) -> Result<StatusFacts, String> {
    let read = || -> Result<StatusFacts, StoreError> {
        let store = project.graph().store();
        let facts = StatusFacts {
            index_path: code_graph_dir(project_path),
            db_bytes: stat_index(project.db_path()).db_bytes,
            wal_bytes: store.wal_size_bytes(),
            wal_heal_threshold: *WAL_HEAL_THRESHOLD_BYTES,
            changes: count_changes_since_index(project.root(), store, &project_scan_config(project.root(), None))?,
            search_sidecar: matches!(project.search().as_deref(), Ok(Some(_))),
            rebuild_in_progress: is_rebuild_in_progress(project_path),
            mismatch,
            current_extraction_version: EXTRACTION_VERSION,
            version: env!("CARGO_PKG_VERSION").to_string(),
            project_path: project_path.to_path_buf(),
            ..Default::default()
        };
        let facts = read_status_facts(store, facts)?;
        Ok(with_index_facts(facts, read_index_status_facts(store, project.root())?))
    };
    read().map_err(|e| e.to_string())
}

/// `<red err glyph> Failed to get status: <message>` on `err`; exit 1.
fn failed(g: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(err, "{} Failed to get status: {message}", g.colors.paint(g.colors.red, g.err));
    1
}
