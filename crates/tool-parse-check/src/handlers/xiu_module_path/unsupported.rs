//! `unsupported`: the answer C1 and C2 give for a language other than Rust or Python.
//!
//! It reads the index's state, so it has no unit test: `zit_xiu_module_path_unsupported` and
//! `zit_xiu_imports_unsupported` (crates/tool-parse-check/tests/parse_check/) assert its answer whole.

use super::in_one_state;
use ::server_core::protocol::ToolResult;
use ::tool_support::project::IndexedProject;
use serde_json::json;

/// `{"unsupported": "not supported for <language> yet"}` (server spec rule 57), answered in one state of `project`'s
/// index: that object with its `indexState` and nothing else, no completeness and no used files.
pub fn unsupported(project: &IndexedProject, language: &str) -> ToolResult {
    in_one_state(project, json!({ "unsupported": format!("not supported for {language} yet") }))
}
