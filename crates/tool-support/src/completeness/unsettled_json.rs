//! `unsettled_json`: the JSON answer of a read whose every try saw the index change.

use ::store::LayerState;
use serde_json::json;

use super::{completeness_json, index_state_json, unsettled_completeness};

/// A pretty-printed object of `completeness` (`unsettled_completeness`) and `indexState` (`states`, the last states
/// seen), with no closing newline (SPEC-codegraph-server rule 54).
pub fn unsettled_json(states: &[LayerState]) -> String {
    let value = json!({
        "completeness": completeness_json(&unsettled_completeness()),
        "indexState": index_state_json(states),
    });
    // Serializing a `Value` cannot fail: every key is a string.
    serde_json::to_string_pretty(&value).unwrap_or_default()
}
