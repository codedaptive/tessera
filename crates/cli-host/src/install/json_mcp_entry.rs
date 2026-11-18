//! The `codegraph` MCP entry in a JSON config's `mcpServers` (Claude's and Cursor's): detect, add and remove it.
//! The three functions are one entry's add, find and remove, kept together so the entry's shape is in one place.
//! Key order is kept because the workspace builds serde_json with `preserve_order`.

use serde_json::{json, Value};

const SERVERS: &str = "mcpServers";
const NAME: &str = "codegraph";

/// True when `mcpServers` has a `codegraph` entry.
pub fn has_json_codegraph_entry(config: &Value) -> bool {
    config.get(SERVERS).and_then(|servers| servers.get(NAME)).is_some()
}

/// Sets `mcpServers.codegraph` to run `command serve --mcp`, adding `mcpServers` at the end when missing. The
/// caller checks that `config` is an object whose `mcpServers`, when present, is an object.
pub fn add_json_mcp_entry(config: &mut Value, command: &str) {
    let Some(object) = config.as_object_mut() else { return };
    let servers = object.entry(SERVERS).or_insert_with(|| json!({}));
    if let Some(servers) = servers.as_object_mut() {
        servers.insert(NAME.to_owned(), json!({"command": command, "args": ["serve", "--mcp"]}));
    }
}

/// Removes `mcpServers.codegraph` when its `command` is `command`; true when it did.
pub fn remove_json_mcp_entry(config: &mut Value, command: &str) -> bool {
    let Some(servers) = config.get_mut(SERVERS).and_then(Value::as_object_mut) else { return false };
    if servers.get(NAME).and_then(|entry| entry.get("command")).and_then(Value::as_str) != Some(command) {
        return false;
    }
    servers.shift_remove(NAME).is_some()
}
