use super::json_mcp_entry::{add_json_mcp_entry, has_json_codegraph_entry, remove_json_mcp_entry};
use serde_json::json;

#[test]
fn zut_add_creates_entry_and_preserves_other_keys() {
    let mut config = json!({"first": 1, "mcpServers": {"other": {"command": "other"}}, "last": 2});
    let keys: Vec<_> = config.as_object().unwrap().keys().cloned().collect();
    add_json_mcp_entry(&mut config, "/bin/tessera");
    assert_eq!(config["mcpServers"]["codegraph"], json!({"command":"/bin/tessera", "args":["serve", "--mcp"]}));
    assert_eq!(config["mcpServers"]["other"], json!({"command":"other"}));
    assert_eq!(config["first"], 1);
    assert_eq!(config["last"], 2);
    assert_eq!(config.as_object().unwrap().keys().cloned().collect::<Vec<_>>(), keys);
    assert!(has_json_codegraph_entry(&config));
    let mut empty = json!({});
    add_json_mcp_entry(&mut empty, "tessera");
    assert_eq!(empty["mcpServers"]["codegraph"]["command"], "tessera");
}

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
