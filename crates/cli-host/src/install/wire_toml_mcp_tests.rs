mod integration {
    use super::super::{harness::Harness, install_manifest::InstallManifest, wire_toml_mcp::wire_toml_mcp};
    use shared::test_support::TempDir;

    #[test]
    fn zit_appends_the_block_replaces_its_own_and_leaves_a_foreign_one() {
        let t = TempDir::new("wire-toml");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("home/.codex/config.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "model = \"o3\"\n").unwrap();
        let mut out = Vec::new();
        wire_toml_mcp(Harness::Codex, &path, "/old", &mut manifest, &mut out).unwrap();
        wire_toml_mcp(Harness::Codex, &path, "/new", &mut manifest, &mut out).unwrap();
        let block = "[mcp_servers.codegraph]\ncommand = \"/new\"\nargs = [\"serve\", \"--mcp\"]\n";
        assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("model = \"o3\"\n\n{block}"));
        assert_eq!((manifest.items[0].command.as_deref(), manifest.items[0].created_file), (Some("/new"), false));
        let foreign = t.join("other/config.toml");
        std::fs::create_dir_all(foreign.parent().unwrap()).unwrap();
        std::fs::write(&foreign, block).unwrap();
        wire_toml_mcp(Harness::Codex, &foreign, "/b/tessera", &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read_to_string(&foreign).unwrap(), block);
        assert!(String::from_utf8(out).unwrap().contains("skipped MCP for codex"));
    }
}
