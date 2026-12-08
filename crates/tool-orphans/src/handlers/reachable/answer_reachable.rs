//! `answer_reachable`: Xiu's B2 answer, who reaches one symbol (server spec rules 57 and 60).
//!
//! It opens the index and reads files on disk, so it has no unit test. The integration test
//! `crates/tessera/tests/tools/xiu_reachable.rs` proves it.

use super::read_reachable::read_reachable;
use crate::orphans::reach::FolderShape;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::tool_support::folder::is_partial_folder;
use ::tool_support::handlers::xiu::lookup_target;
use ::tool_support::handlers::{
    answer_json_in_one_state, answer_json_in_one_state_caught_up, error_result, OneStateAnswer,
};
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

/// Answers the `symbol` argument, an id or a name, always as JSON. A missing, non-string or empty `symbol` is an
/// error; a `format` other than `json` is guidance, read from no state. The symbol is looked up as `symbol` does
/// (`lookup_target`, caught up once when `fresh_sync` is lent): a name matching several symbols, or none, answers
/// that `candidates` or `not_found` object with the state it was read from (rule 57) and no completeness. Otherwise
/// `read_reachable` answers in one state of the index, caught up once when it used a stale file.
pub fn answer_reachable(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let Some(query) = args.get("symbol").and_then(Value::as_str).filter(|query| !query.is_empty()) else {
        return error_result("symbol must be a non-empty string");
    };
    match args.get("format") {
        None => {}
        Some(Value::String(format)) if format == "json" => {}
        Some(Value::String(format)) => return ToolResult::text(format!("✗ format must be json, got \"{format}\"")),
        Some(_) => return ToolResult::text("✗ format must be json.".to_string()),
    }
    let target = match lookup_target(project, query, fresh_sync) {
        Ok(target) => target,
        Err(miss) => {
            let body = serde_json::to_string_pretty(&miss).unwrap_or_default();
            return answer_json_in_one_state(project, |_| OneStateAnswer::Answer {
                body: body.clone(),
                tail: String::new(),
                completeness: None,
                used: Vec::new(),
            });
        }
    };
    let shape = FolderShape { sparse: is_partial_folder(project.root()), has_base: project.has_base() };
    answer_json_in_one_state_caught_up(project, fresh_sync, |project| read_reachable(project, &target, &shape))
}
