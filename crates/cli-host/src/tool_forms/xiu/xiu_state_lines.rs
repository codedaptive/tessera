//! `xiu_state_lines`: the state lines (server spec rule 53) that end a Xiu command's text answer.

use ::tool_support::completeness::stale_file_lines;
use serde_json::Value;

/// One `Stale: <path>` line per path of `stale`, then per string of `answer["staleFiles"]`, each path once
/// (`stale_file_lines`); then one `Index: <revision> write <writes>` line per entry of `answer["indexState"]`, top
/// layer first, `no revision` when the revision is null or empty. Each line ends "\n"; empty when the answer names
/// no stale file and no state.
pub(crate) fn xiu_state_lines(stale: &[String], answer: &Value) -> String {
    let named = answer["staleFiles"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let mut paths: Vec<String> = Vec::new();
    for path in stale.iter().map(String::as_str).chain(named) {
        if !paths.iter().any(|kept| kept == path) {
            paths.push(path.to_string());
        }
    }
    let mut lines = stale_file_lines(&paths);
    if !lines.is_empty() {
        lines.push('\n');
    }
    for layer in answer["indexState"].as_array().into_iter().flatten() {
        let revision = layer["revision"].as_str().filter(|revision| !revision.is_empty()).unwrap_or("no revision");
        lines += &format!("Index: {revision} write {}\n", layer["writes"]);
    }
    lines
}
