//! `changed_json`: the JSON `codegraph_changed` answers.

use serde_json::{json, Value};

/// `{"accepted": [...], "refused": [{"path", "reason"}, ...], "changed": n}`, with `refused` in the order given
/// (server spec rule 38 gives `accepted` and `refused`).
pub fn changed_json(accepted: &[String], refused: &[(&str, &str)], changed: usize) -> Value {
    json!({
        "accepted": accepted,
        "refused": refused
            .iter()
            .map(|(path, reason)| json!({"path": path, "reason": reason}))
            .collect::<Vec<Value>>(),
        "changed": changed
    })
}
