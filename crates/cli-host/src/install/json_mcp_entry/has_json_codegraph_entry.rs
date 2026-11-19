//! `has_json_codegraph_entry`: whether a JSON config has the `codegraph` entry.

use super::{name::NAME, servers::SERVERS};
use serde_json::Value;

/// True when `mcpServers` has a `codegraph` entry.
pub fn has_json_codegraph_entry(config: &Value) -> bool {
    config.get(SERVERS).and_then(|servers| servers.get(NAME)).is_some()
}
