//! `with_answer_checkpoint_properties`: a tool definition with the optional `fresh` and `checkpoint` properties
//! (fork 4fdda779 src/mcp/tools.ts:2067-2094).

use serde_json::{json, Value};

/// Appends `fresh` then `checkpoint` to `inputSchema.properties`, creating the object when missing; `required` and
/// everything else are untouched. The properties carry the fork's names and types (fork 4fdda779
/// src/mcp/tools.ts:2067-2094). `fresh` has the fork's description (tools.ts:2074); `checkpoint`'s says what
/// Tessera serves (dirty=unknown in place of the fork's hash of uncommitted changes).
pub fn with_answer_checkpoint_properties(mut definition: Value) -> Value {
    let Some(schema) = definition.get_mut("inputSchema").and_then(Value::as_object_mut) else {
        return definition;
    };
    let properties = schema.entry("properties").or_insert_with(|| json!({}));
    if let Some(properties) = properties.as_object_mut() {
        properties.insert("fresh".into(), json!({
            "type": "boolean",
            "description": "Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line.",
        }));
        properties.insert("checkpoint".into(), json!({
            "type": "boolean",
            "description": "End the answer with a Checkpoint line without waiting: git HEAD, whether the working tree has uncommitted changes (dirty=unknown when it has, until their hash is served), and how many files the index has not caught up with.",
        }));
    }
    definition
}
