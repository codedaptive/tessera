//! `checkpoint_command`: `checkpoint [path] [--fresh] [-j, --json]` (fork 4fdda779 cli.ts:318-352,
//! runCheckpointCommand; cli.ts:102-132 freshBeforeAnswer), asked of the machine server.

use super::{checkpoint_help::checkpoint_help, failed::failed, parse_checkpoint_args::parse_checkpoint_args};
use ::cli_support::{ask_server_command, nearest_codegraph_folder, ControlFailure, GlyphChoice, Glyphs};
use ::server_core::protocol::CliCommandRequest;
use ::shared::git::resolve_path;
use std::io::Write;
use std::path::Path;

/// The environment the server-side answer (`CheckpointCliCommand`) reads from the request: the `--fresh` bound.
const ENV: &[&str] = &["CODEGRAPH_FRESH_TIMEOUT_MS"];

/// Parses `args` (argument errors and help are answered here) and has the machine server answer the rest
/// (`CheckpointCliCommand`, server spec rule 39): the CLI picks the nearest `.codegraph` folder at or above the
/// `[path]` operand resolved against `cwd` without opening its index, and prints what the server answers. The
/// answer is the checkpoint of that index: text, or one JSON line with `-j`; `--fresh` first has the server's
/// index builder sync until nothing is pending or CODEGRAPH_FRESH_TIMEOUT_MS passes, and a `--fresh` that ends
/// not fresh says why (the text's `Note:` line, on `err` with `-j`). Exit 0 fresh, 3 not fresh, 1 on an argument
/// error, an uninitialized project (no folder, or the server finds no initialized index in it) or a failure; help
/// is 0. Error lines carry the error glyph uncoloured, as the fork's extension commands print them.
pub fn checkpoint_command(
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_checkpoint_args(args) {
        Ok(parsed) => parsed,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if parsed.help {
        return match write!(out, "{}", checkpoint_help()) {
            Ok(()) => 0,
            Err(error) => failed(glyphs, err, &error.to_string()),
        };
    }
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().filter(|p| !p.is_empty()).unwrap_or(".")));
    let not_initialized = |err: &mut dyn Write| {
        let _ = writeln!(err, "{} CodeGraph not initialized in {}", glyphs.err, start.display());
        1
    };
    let Some(index_root) = nearest_codegraph_folder(&start) else {
        return not_initialized(err);
    };
    let request = CliCommandRequest {
        command: "checkpoint".to_string(),
        args: args.to_vec(),
        launch_dir: cwd.to_path_buf(),
        index_root,
        glyphs: serde_json::json!(GlyphChoice::of(glyphs)),
        env: ENV.iter().filter_map(|name| Some(((*name).to_string(), std::env::var(name).ok()?))).collect(),
        stdin: None,
    };
    match ask_server_command(&|name| std::env::var(name).ok(), &request, out, err) {
        Ok(code) => code,
        Err(ControlFailure::NotInitialized) => not_initialized(err),
        Err(ControlFailure::Failed(why)) => failed(glyphs, err, &why),
    }
}
