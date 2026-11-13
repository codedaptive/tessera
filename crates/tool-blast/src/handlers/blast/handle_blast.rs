use super::{focus_dirs_text, run_blast, BlastArgs, BlastFocus};
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::focus::{focus_prefixes_of_call, SESSION_FOCUS_ARG};
use ::tool_support::handlers::tool_failure;
use ::tool_support::project::IndexedProject;
use ::tool_support::queries_shared::store_over;
use serde_json::{Map, Value};
use vcs::GitVcs;

/// Port of extension.ts `blastTool.handle` and blast/index.ts `blastToolHandler`: inputs of the wrong type, a bad
/// value, an unknown base and a directory with no readable diff are all success-shaped guidance, never an error
/// (the fork's "errors teach abandonment"); only a failed store read is a tool failure. The worktree notice is the
/// caller's (`_mismatch` is unread).
pub fn handle_blast(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let blast_args = match blast_args_of_call(project, args) {
        Ok(blast_args) => blast_args,
        Err(guidance) => return ToolResult::text(guidance),
    };
    let store = store_over(project.graph().store());
    match run_blast(&GitVcs::default(), &store, project.root(), &blast_args) {
        Ok(text) => ToolResult::text(text),
        Err(error) => tool_failure(&error.to_string()),
    }
}

/// The call's inputs, each type-checked as the fork's handler checks it; a JSON null is absent.
fn blast_args_of_call(project: &IndexedProject, args: &Map<String, Value>) -> Result<BlastArgs, &'static str> {
    let present = |key: &str| args.get(key).filter(|value| !value.is_null());
    let base = match present("base") {
        None => None,
        Some(Value::String(base)) => Some(base.clone()),
        Some(_) => return Err("✗ base must be a git ref given as a string, e.g. \"origin/main\"."),
    };
    let depth = match present("depth") {
        Some(depth) if !depth.is_string() && !depth.is_number() => {
            return Err("✗ depth must be a positive number or \"all\".")
        }
        depth => depth.cloned(),
    };
    let format = match present("format") {
        None => None,
        Some(Value::String(format)) => Some(format.clone()),
        Some(_) => return Err("✗ format must be text, markdown or json."),
    };
    let strict = match present("strict") {
        None => false,
        Some(Value::Bool(strict)) => *strict,
        Some(_) => return Err("✗ strict must be true or false."),
    };
    Ok(BlastArgs { base, depth, format, strict, focus: focus_of_call(project, args) })
}

/// The session focus as it applies to this index, or `None` when the session has none. A session with a focus
/// keeps it even when the focus holds the whole index (prefixes `None`): json then carries an empty `outsideFocus`.
fn focus_of_call(project: &IndexedProject, args: &Map<String, Value>) -> Option<BlastFocus> {
    let entries: Vec<String> = args
        .get(SESSION_FOCUS_ARG)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    if entries.is_empty() {
        return None;
    }
    let prefixes = focus_prefixes_of_call(project, args, false);
    let dirs = focus_dirs_text(prefixes.as_deref().unwrap_or_default(), &entries);
    Some(BlastFocus { prefixes, dirs })
}
