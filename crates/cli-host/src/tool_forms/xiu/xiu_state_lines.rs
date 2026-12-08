//! `xiu_state_lines`: the state lines (server spec rule 53) that end the text answers of `symbol`, `symbols-in` and
//! `changed`; `parse-check` reads no index rows or state and has none.

use ::store::{IndexCompletion, LayerId, LayerState};
use ::tool_support::completeness::{index_state_line, stale_block};
use serde_json::Value;

/// One `Stale: <path>` line per path of `stale`, then per string of `answer["staleFiles"]`, each path once
/// (`stale_block`); then one `Index: <revision> write <writes>` line per entry of `answer["indexState"]`, top layer
/// first (`index_state_line`). Each line ends "\n"; empty when the answer names no stale file and no state.
pub(crate) fn xiu_state_lines(stale: &[String], answer: &Value) -> String {
    let named = answer["staleFiles"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let mut paths: Vec<String> = Vec::new();
    for path in stale.iter().map(String::as_str).chain(named) {
        if !paths.iter().any(|kept| kept == path) {
            paths.push(path.to_string());
        }
    }
    // `index_state_line` reads a layer's revision and write count alone, so the layer is named by its folder and
    // counted complete.
    let states: Vec<LayerState> = answer["indexState"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|state| LayerState {
            layer: LayerId::new(state["folder"].as_str().unwrap_or_default()),
            recorded_revision: state["revision"].as_str().map(String::from),
            writes: state["writes"].as_u64().unwrap_or_default(),
            completion: IndexCompletion::Complete,
        })
        .collect();
    let index = index_state_line(&states);
    let index_block = if index.is_empty() { index } else { format!("{index}\n") };
    format!("{}{index_block}", stale_block(&paths))
}
