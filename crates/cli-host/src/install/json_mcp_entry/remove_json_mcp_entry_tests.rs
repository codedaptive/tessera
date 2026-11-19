use super::{has_json_codegraph_entry::has_json_codegraph_entry, remove_json_mcp_entry::remove_json_mcp_entry};
use serde_json::json;

#[test]
fn zut_remove_only_our_command() {
    let mut config = json!({"mcpServers":{"codegraph":{"command":"foreign"},"other":{}}});
    assert!(!remove_json_mcp_entry(&mut config, "ours"));
    assert!(has_json_codegraph_entry(&config));
    assert!(remove_json_mcp_entry(&mut config, "foreign"));
    assert!(!has_json_codegraph_entry(&config));
    assert_eq!(config["mcpServers"]["other"], json!({}));
    assert!(!remove_json_mcp_entry(&mut config, "foreign"));
}
