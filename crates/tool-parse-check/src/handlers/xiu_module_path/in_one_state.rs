//! `in_one_state`: a C1 or C2 JSON answer given with the index state it is read in.
//!
//! It reads the index's state, so it has no unit test: the integration tests of
//! crates/tool-parse-check/tests/parse_check/xiu_imports.rs and xiu_module_path.rs prove it.

use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::{answer_json_in_one_state, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::Value;

/// `value` answered with the index state it is given in (`indexState`), and no completeness or used files.
pub(crate) fn in_one_state(project: &IndexedProject, value: Value) -> ToolResult {
    let body = serde_json::to_string_pretty(&value).unwrap_or_default();
    answer_json_in_one_state(project, |_| OneStateAnswer::Answer {
        body: body.clone(),
        tail: String::new(),
        completeness: None,
        used: Vec::new(),
    })
}
