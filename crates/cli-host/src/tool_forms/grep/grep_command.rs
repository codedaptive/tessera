//! `<program> grep`: search the indexed files and group the hits by symbol (fork grep-command.ts `runGrepCommand`),
//! asked of the machine server.

use super::grep_usage::grep_usage;
use super::parse_grep_args::parse_grep_args;
use ::cli_support::{ask_server_command, nearest_codegraph_folder, ControlFailure, GlyphChoice, Glyphs};
use ::server_core::protocol::CliCommandRequest;
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

/// Runs `grep` on `args` (the words after the command) from `cwd` and returns the exit code. Bad arguments are
/// answered here: `✗` and the error, then the usage, on `err`, exit 1. The index root is `-p|--path` resolved
/// against `cwd` when given (no upward walk), else the nearest folder at or above `cwd` holding the index data
/// folder, found without opening an index; with none, or when the server finds no initialized index there, one
/// `✗` line on `err` says so, exit 1. Otherwise the machine server answers (`GrepCliCommand`, server spec rule 39)
/// and its stdout, stderr and exit code are the command's; a server that cannot be reached or asked is `✗` and
/// why, exit 1. The lines carry a literal `✗`, so `glyphs` only travels with the request.
pub fn grep_command(
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_grep_args(args) {
        Ok(parsed) => parsed,
        Err(error) => {
            let _ = write!(err, "✗ {error}\n{}", grep_usage());
            return 1;
        }
    };
    let explicit = parsed.project_path.as_deref().map(|path| resolve_path(cwd, Path::new(path)));
    let no_index = |err: &mut dyn Write| {
        let _ = match &explicit {
            Some(root) => writeln!(err, "✗ no codegraph index at {} — run {PROGRAM_NAME} init there first", root.display()),
            None => writeln!(
                err,
                "✗ no codegraph index at or above {} — run {PROGRAM_NAME} init in the project first",
                cwd.display()
            ),
        };
        1
    };
    let found = match &explicit {
        Some(root) => nearest_codegraph_folder(root).filter(|found| found == root),
        None => nearest_codegraph_folder(cwd),
    };
    let Some(index_root) = found else {
        return no_index(err);
    };
    let request = CliCommandRequest {
        command: "grep".to_string(),
        args: args.to_vec(),
        launch_dir: cwd.to_path_buf(),
        index_root,
        glyphs: serde_json::json!(GlyphChoice::of(glyphs)),
        // The server-side answer reads no environment variable of the command's.
        env: Default::default(),
        stdin: None,
    };
    match ask_server_command(&|name| std::env::var(name).ok(), &request, out, err) {
        Ok(code) => code,
        Err(ControlFailure::NotInitialized) => no_index(err),
        Err(ControlFailure::Failed(why)) => {
            let _ = writeln!(err, "✗ {why}");
            1
        }
    }
}
