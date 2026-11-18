use super::has_json_codegraph_entry;
use serde_json::json;

#[test]
fn zut_only_a_codegraph_key_under_mcp_servers_counts() {
    assert!(has_json_codegraph_entry(&json!({"mcpServers": {"codegraph": {"command": "/x"}}})));
    assert!(has_json_codegraph_entry(&json!({"mcpServers": {"other": {}, "codegraph": {}}})));
    assert!(!has_json_codegraph_entry(&json!({})));
    assert!(!has_json_codegraph_entry(&json!({"mcpServers": {"other": {"command": "codegraph"}}})));
    assert!(!has_json_codegraph_entry(&json!({"codegraph": {"command": "/x"}})));
    assert!(!has_json_codegraph_entry(&json!({"mcp": {"codegraph": {}}})));
}
