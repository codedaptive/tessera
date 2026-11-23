use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use crate::grep::format::format_grep_result;
use crate::grep::format::grep_result_json;
use crate::grep::format::zero_hit_note;
use crate::grep::grep_index;
use ::tool_support::text_search::GrepError;
use ::tool_support::text_search::GrepOptions;
use ::tool_support::folder::{is_outside_folder, outside_folder_text};
use ::tool_support::handlers::error_result;
use ::tool_support::handlers::focus::focus_prefixes_of_call;
use ::tool_support::handlers::focus::nothing_in_focus_text;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Port of grep-mcp.ts `handleGrepTool`: inputs, focus fallback, and success-shaped guidance. An `in` prefix with
/// nothing indexed under it that lies outside a partial folder (`is_outside_folder`) gives `outside_folder_text`.
pub fn handle_grep(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let Some(pattern) = args.get("pattern").and_then(Value::as_str) else {
        return ToolResult::text(
            "codegraph_grep needs a `pattern` string (a regex, or a literal with fixed: true).",
        );
    };
    if args
        .get("strict")
        .is_some_and(|value| !value.is_null() && !value.is_boolean())
    {
        return ToolResult::text("strict must be true or false.");
    }
    match answer(project, args, pattern) {
        Ok(text) => ToolResult::text(text),
        Err(GrepError::Pattern(message)) => ToolResult::text(format!(
            "invalid pattern \"{pattern}\": {message}. Fix the regex, or pass fixed: true to search for it literally."
        )),
        Err(GrepError::Scope(message)) => match args.get("in").and_then(Value::as_str) {
            Some(scope) if is_outside_folder(project.root(), scope) => {
                ToolResult::text(outside_folder_text(scope))
            }
            _ => ToolResult::text(format!(
                "{message}. Pass a repo-relative path prefix that holds indexed files, or omit `in`."
            )),
        },
        Err(error) => error_result(&format!(
            "grep failed: {error}. Retry once; if it fails again, codegraph_grep is unavailable here."
        )),
    }
}

fn answer(
    project: &IndexedProject,
    args: &Map<String, Value>,
    pattern: &str,
) -> Result<String, GrepError> {
    let mut options = GrepOptions {
        in_prefix: args.get("in").and_then(Value::as_str).map(str::to_owned),
        fixed: args.get("fixed").and_then(Value::as_bool) == Some(true),
        ignore_case: args.get("ignore_case").and_then(Value::as_bool) == Some(true),
        strict: args.get("strict").and_then(Value::as_bool) == Some(true),
        focus: focus_prefixes_of_call(project, args, true),
        ..Default::default()
    };
    let result = grep_index(project, pattern, &options)?;
    if args.get("json").and_then(Value::as_bool) == Some(true) {
        return Ok(grep_result_json(&result));
    }
    if result.total_hits > 0 {
        return Ok(format_grep_result(&result));
    }
    let Some(prefixes) = options.focus.take() else {
        return Ok(zero_hit_note(&result));
    };
    // A zero-cap unfocused search counts every hit without freshness or symbol lookups.
    options.max_hits = 0;
    let whole = grep_index(project, pattern, &options)?;
    if whole.truncated.hits > 0 {
        return Ok(nothing_in_focus_text(args, &prefixes));
    }
    Ok(zero_hit_note(&whole))
}
