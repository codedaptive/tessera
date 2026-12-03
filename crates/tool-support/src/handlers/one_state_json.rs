//! `one_state_json`: a tool's JSON answer from its one-state read, ending with the state it was read from.

use ::server_core::protocol::ToolResult;
use ::store::StateRead;
use serde_json::{json, Value};

use super::one_state_answer::OneStateAnswer;
use super::one_state_text::one_state_text;
use crate::completeness::{completeness_json, index_state_json, unsettled_completeness};

/// The JSON answer of a one-state read (SPEC-codegraph-server rules 45, 53 and 54), the sibling of `one_state_text`.
/// A `Failed` answer is returned as it is, and an `Answer` with an empty `body` is guidance text, answered as
/// `one_state_text` answers it. Any other `body` is a pretty-printed JSON object, never cut: before its last `}` it
/// gets `completeness` (with `add_state`'s `incomplete-index` and `stale` reasons) when it has one, `indexState`, and
/// `staleFiles` when `stale` names any file; what followed that `}`, then `tail`, are kept after it. An `Unsettled`
/// read has no rows: an object of `unsettled_completeness` and the last states seen, with no closing newline.
pub fn one_state_json(outcome: StateRead<OneStateAnswer>, stale: &[String]) -> ToolResult {
    if matches!(&outcome, StateRead::Read { value: OneStateAnswer::Answer { body, .. }, .. } if body.is_empty()) {
        return one_state_text(outcome, stale);
    }
    match outcome {
        StateRead::Read { value: OneStateAnswer::Failed(result), .. } => result,
        StateRead::Read { value: OneStateAnswer::Answer { body, tail, completeness, .. }, states } => {
            let mut keys = Vec::new();
            if let Some(mut judged) = completeness {
                judged.add_state(&states, stale);
                keys.push(("completeness", completeness_json(&judged)));
            }
            keys.push(("indexState", index_state_json(&states)));
            if !stale.is_empty() {
                keys.push(("staleFiles", json!(stale)));
            }
            ToolResult::text(format!("{}{tail}", spliced(&body, &keys)))
        }
        StateRead::Unsettled { states } => {
            let value = json!({
                "completeness": completeness_json(&unsettled_completeness()),
                "indexState": index_state_json(&states),
            });
            // Serializing a `Value` cannot fail: every key is a string.
            ToolResult::text(serde_json::to_string_pretty(&value).unwrap_or_default())
        }
    }
}

/// `body` with `keys` added as members of its outermost object, before its last `}`, at two-space indent. The body
/// is spliced as text, never parsed, because it may hold lone-surrogate escapes a JSON parser refuses.
fn spliced(body: &str, keys: &[(&str, Value)]) -> String {
    let close = body.rfind('}').unwrap_or(body.len());
    let members = body[..close].trim_end();
    let mut out = members.to_string();
    for (index, (key, value)) in keys.iter().enumerate() {
        let comma = if index == 0 && members.ends_with('{') { "" } else { "," };
        // Serializing a `Value` cannot fail: every key is a string.
        let pretty = serde_json::to_string_pretty(value).unwrap_or_default().replace('\n', "\n  ");
        out.push_str(&format!("{comma}\n  \"{key}\": {pretty}"));
    }
    format!("{out}\n{}", &body[close..])
}
