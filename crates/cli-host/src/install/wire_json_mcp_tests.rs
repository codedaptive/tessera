mod integration {
    use super::super::{harness::Harness, install_manifest::InstallManifest, wire_json_mcp::wire_json_mcp};
    use shared::test_support::TempDir;

    #[test]
    fn zit_writes_pretty_json_records_creation_and_refuses_non_objects() {
        let t = TempDir::new("wire-json");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("home/.cursor/mcp.json");
        let mut out = Vec::new();
        wire_json_mcp(Harness::Cursor, &path, "/b/tessera", &mut manifest, &mut out).unwrap();
        let expected = "{\n  \"mcpServers\": {\n    \"codegraph\": {\n      \"command\": \"/b/tessera\",\n      \"args\": [\n        \"serve\",\n        \"--mcp\"\n      ]\n    }\n  }\n}\n";
        assert_eq!(std::fs::read_to_string(&path).unwrap(), expected);
        let mcp = manifest.items.last().unwrap();
        assert_eq!((mcp.created_file, mcp.command.as_deref(), mcp.harness), (true, Some("/b/tessera"), Some(Harness::Cursor)));
        let bad = t.join("home/.claude.json");
        for text in ["[1]", "{\"mcpServers\": 3}", "not json"] {
            std::fs::write(&bad, text).unwrap();
            assert!(wire_json_mcp(Harness::Claude, &bad, "/b/tessera", &mut manifest, &mut out).is_err());
            assert_eq!(std::fs::read_to_string(&bad).unwrap(), text);
        }
    }
}
