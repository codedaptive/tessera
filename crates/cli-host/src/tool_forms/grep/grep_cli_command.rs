//! `GrepCliCommand`: the `<program> grep` command answered in the machine server (server spec rule 39).

use super::grep_cli_args::GrepCliArgs;
use super::grep_usage::grep_usage;
use super::parse_grep_args::parse_grep_args;
use super::write_grep_answer::write_grep_answer;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use ::tool_grep::grep::grep_index;
use ::tool_support::folder::{is_outside_folder, is_partial_folder, outside_folder_text};
use ::tool_support::project::{with_indexed_project, IndexedProject};
use ::tool_support::text_search::{GrepError, GrepOptions};
use std::io::Write;

/// The `grep` command's `CliCommand`, registered under `grep`.
pub struct GrepCliCommand;

impl CliCommand for GrepCliCommand {
    /// What `grep_command` prints for the request's words, searched in the index at its `index_root`, opened
    /// through the server's table: exit 0 for an answer, zero hits included; 1 with `✗` lines on stderr for bad
    /// arguments (plus the usage), a failed open, a bad pattern or scope, or a failed search. It calls
    /// `grep_index` and the grep formatters rather than the MCP handler, which answers a bad pattern, a bad scope
    /// and zero hits alike as success text, where the exit codes tell them apart. An `--in` scope with nothing
    /// indexed under it that lies outside a partial folder (`is_outside_folder`) is reported as
    /// `outside_folder_text`, still exit 1: the CLI says it cannot search there, where the MCP form answers it as
    /// success text since MCP has no exit code. An answer from a partial folder (`is_partial_folder`) carries the
    /// partial-index sign. A CLI command has no session focus.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_grep(call, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

/// Parses the request's words, opens its index root and writes the search's answer; the exit code.
fn answer_grep(call: &CliCommandCall<'_>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let parsed = match parse_grep_args(&call.request.args) {
        Ok(parsed) => parsed,
        Err(error) => {
            let _ = write!(err, "✗ {error}\n{}", grep_usage());
            return 1;
        }
    };
    let root = &call.request.index_root;
    let searched = call.projects.open(root).and_then(|handle| {
        with_indexed_project(handle.as_ref(), |project| search(project, &parsed, out, err))
            .ok_or_else(|| format!("the project at {} is not an indexed project", root.display()))
    });
    searched.unwrap_or_else(|message| {
        let _ = writeln!(err, "✗ {message}");
        1
    })
}

/// The search with the parsed options, its scope error restated for a scope outside a partial folder, written by
/// `write_grep_answer`.
fn search(project: &IndexedProject, parsed: &GrepCliArgs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let options = GrepOptions {
        in_prefix: parsed.in_prefix.clone(),
        fixed: parsed.fixed,
        ignore_case: parsed.ignore_case,
        strict: parsed.strict,
        ..GrepOptions::default()
    };
    let answer = match (grep_index(project, &parsed.pattern, &options), options.in_prefix.as_deref()) {
        (Err(GrepError::Scope(_)), Some(prefix)) if is_outside_folder(project.root(), prefix) => {
            Err(GrepError::Scope(outside_folder_text(prefix)))
        }
        (answer, _) => answer,
    };
    let partial = answer.is_ok() && is_partial_folder(project.root());
    write_grep_answer(answer, &parsed.pattern, parsed.json, partial, out, err)
}
