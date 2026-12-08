//! `unsupported`: the answer C1 and C2 give for a language other than Rust or Python.
//!
//! No sibling test: one literal object, which `zit_xiu_module_path_unsupported` and `zit_xiu_imports_unsupported`
//! (crates/tool-parse-check/tests/parse_check/) assert whole.

use ::server_core::protocol::ToolResult;
use serde_json::json;

/// `{"unsupported": "not supported for <language> yet"}` (server spec rule 57), that object alone with no
/// `indexState`, so Xiu can pass the words on as they are.
pub fn unsupported(language: &str) -> ToolResult {
    ToolResult::text(json!({ "unsupported": format!("not supported for {language} yet") }).to_string())
}
