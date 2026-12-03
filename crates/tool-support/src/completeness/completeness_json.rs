//! `completeness_json`: an answer's completeness as its JSON object.

use serde_json::{json, Value};

use super::Completeness;

/// `{"complete": <bool>, "reasons": [{"kind": "<kind>", "detail": "<words>"}]}`, keys in that order and reasons in
/// rule 46's order, stable within a kind (SPEC-codegraph-server rule 45).
pub fn completeness_json(c: &Completeness) -> Value {
    let mut reasons: Vec<_> = c.reasons.iter().collect();
    reasons.sort_by_key(|reason| reason.kind);
    let reasons: Vec<Value> = reasons
        .iter()
        .map(|reason| json!({"kind": reason.kind.as_str(), "detail": reason.detail}))
        .collect();
    json!({"complete": c.is_complete(), "reasons": reasons})
}
