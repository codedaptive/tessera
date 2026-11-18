//! `remove_json_mcp_entry`: take our `codegraph` entry out of a JSON config.

use super::{name::NAME, servers::SERVERS};
use serde_json::Value;

/// Removes `mcpServers.codegraph` when its `command` is `command`; true when it did.
pub fn remove_json_mcp_entry(config: &mut Value, command: &str) -> bool {
    let Some(servers) = config.get_mut(SERVERS).and_then(Value::as_object_mut) else { return false };
    if servers.get(NAME).and_then(|entry| entry.get("command")).and_then(Value::as_str) != Some(command) {
        return false;
    }
    servers.shift_remove(NAME).is_some()
}
