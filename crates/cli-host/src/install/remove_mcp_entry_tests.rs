mod integration {
    use super::super::{harness::Harness, item_kind::ItemKind, manifest_item::ManifestItem, remove_mcp_entry::remove_mcp_entry};
    use shared::test_support::TempDir;
    use std::path::Path;

    fn item(path: &Path, harness: Harness, created_file: bool) -> ManifestItem {
        ManifestItem { harness: Some(harness), command: Some("/b/tessera".into()), created_file, ..ManifestItem::new(ItemKind::Mcp, path) }
    }

    #[test]
    fn zit_removes_created_empty_servers_and_preserves_other_keys() {
        let t = TempDir::new("remove-created-servers");
        let path = t.join("config.json");
        std::fs::write(&path, r#"{"zeta":1,"mcpServers":{"codegraph":{"command":"/b/tessera"}},"alpha":2}"#).unwrap();
        let item = ManifestItem { created_servers: true, ..item(&path, Harness::Claude, false) };
        remove_mcp_entry(&item, &mut Vec::new()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&text).unwrap(), serde_json::json!({"zeta":1,"alpha":2}));
        assert!(text.find("zeta").unwrap() < text.find("alpha").unwrap(), "{text}");
    }

    #[test]
    fn zit_deletes_a_created_file_left_empty_and_keeps_others() {
        let t = TempDir::new("remove-mcp");
        let entry = "{\"mcpServers\":{\"codegraph\":{\"command\":\"/b/tessera\"}}}";
        let mut out = Vec::new();
        std::fs::write(t.join("created.json"), entry).unwrap();
        remove_mcp_entry(&item(&t.join("created.json"), Harness::Cursor, true), &mut out).unwrap();
        assert!(!t.join("created.json").exists());
        std::fs::write(t.join("theirs.json"), entry).unwrap();
        remove_mcp_entry(&item(&t.join("theirs.json"), Harness::Claude, false), &mut out).unwrap();
        assert_eq!(std::fs::read_to_string(t.join("theirs.json")).unwrap(), "{\n  \"mcpServers\": {}\n}\n");
        let toml = "[mcp_servers.codegraph]\ncommand = \"/b/tessera\"\nargs = [\"serve\", \"--mcp\"]\n";
        std::fs::write(t.join("config.toml"), toml).unwrap();
        remove_mcp_entry(&item(&t.join("config.toml"), Harness::Codex, true), &mut out).unwrap();
        assert!(!t.join("config.toml").exists());
        let changed = toml.replace("/b/tessera", "/foreign");
        std::fs::write(t.join("changed.toml"), &changed).unwrap();
        remove_mcp_entry(&item(&t.join("changed.toml"), Harness::Codex, true), &mut out).unwrap();
        assert_eq!(std::fs::read_to_string(t.join("changed.toml")).unwrap(), changed);
        assert!(String::from_utf8(out).unwrap().contains("changed since install"));
    }
}
