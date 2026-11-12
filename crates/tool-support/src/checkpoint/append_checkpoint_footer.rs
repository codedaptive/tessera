//! `append_checkpoint_footer`: end a successful answer with its Checkpoint line (fork 4fdda779 checkpoint.ts:415-423).

use ::server_core::protocol::ToolResult;
use serde_json::{Map, Value};

use super::{format_checkpoint_text, AnswerCheckpoint};

/// Only when `checkpoint` is exactly `true`: an error result, or one whose first item is missing or not text, is
/// returned unchanged, and `read` runs only when the footer is appended to that first item.
pub fn append_checkpoint_footer(
    mut result: ToolResult,
    args: &Map<String, Value>,
    read: impl FnOnce() -> AnswerCheckpoint,
) -> ToolResult {
    if result.is_error || args.get("checkpoint") != Some(&Value::Bool(true)) {
        return result;
    }
    let Some(first) = result.content.first_mut().filter(|first| first.kind == "text") else {
        return result;
    };
    first.text = format!("{}\n\n{}", first.text, format_checkpoint_text(&read()));
    result
}
