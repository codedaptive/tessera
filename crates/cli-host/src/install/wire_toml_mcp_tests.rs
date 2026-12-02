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

    #[test]
    fn zit_reinstall_replaces_a_recorded_entry_whose_args_span_lines() {
        let t = TempDir::new("wire-toml-multiline");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("config.toml");
        std::fs::write(&path, "model = \"o3\"\n").unwrap();
        let mut out = Vec::new();
        wire_toml_mcp(Harness::Codex, &path, "/old", &mut manifest, &mut out).unwrap();
        let edited = "model = \"o3\"\n\n[mcp_servers.codegraph]\ncommand = \"/old\"\nargs = [\n  [\"x\"],\n]\n[after]\nx = 1\n";
        std::fs::write(&path, edited).unwrap();
        wire_toml_mcp(Harness::Codex, &path, "/new", &mut manifest, &mut out).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "model = \"o3\"\n[after]\nx = 1\n\n[mcp_servers.codegraph]\ncommand = \"/new\"\nargs = [\"serve\", \"--mcp\"]\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn zit_dangling_config_symlink_is_not_written_through() {
        let t = TempDir::new("wire-toml-dangling");
        let path = t.join("config.toml");
        let target = t.join("missing.toml");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let result = wire_toml_mcp(Harness::Codex, &path, "/ours", &mut manifest, &mut Vec::new());
        assert!(result.is_err(), "dangling config must not be written through");
        assert_eq!(std::fs::read_link(&path).unwrap(), target);
        assert!(!target.exists());
    }

    macro_rules! foreign_entry {
        ($name:ident, $text:expr) => {
            #[test]
            fn $name() {
                let t = TempDir::new("wire-toml-foreign");
                let path = t.join("config.toml");
                std::fs::write(&path, $text).unwrap();
                let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
                let mut out = Vec::new();
                wire_toml_mcp(Harness::Codex, &path, "/ours", &mut manifest, &mut out).unwrap();
                assert_eq!(std::fs::read_to_string(&path).unwrap(), $text);
                assert!(String::from_utf8(out).unwrap().contains("skipped MCP for codex"));
            }
        };
    }
    foreign_entry!(zit_foreign_comment_header, "[mcp_servers.codegraph] # mine\ncommand = \"foreign\"\n");
    foreign_entry!(zit_foreign_quoted_header, "[ mcp_servers . \"codegraph\" ]\ncommand = \"foreign\"\n");
    foreign_entry!(zit_foreign_quoted_keys, "[\"mcp_servers\".'codegraph']\ncommand = \"foreign\"\n");
    foreign_entry!(zit_foreign_subtable, "[mcp_servers.codegraph.env]\nKEY = \"foreign\"\n");
    foreign_entry!(zit_foreign_root_dotted_key, "mcp_servers.codegraph.command = \"foreign\"\n");
    foreign_entry!(zit_foreign_table_inline_entry, "[mcp_servers]\ncodegraph = { command = \"foreign\" }\n");
    foreign_entry!(zit_foreign_table_dotted_key, "[mcp_servers]\ncodegraph.command = \"foreign\"\n");
    foreign_entry!(zit_foreign_root_inline_table, "mcp_servers = { other = {} }\n");
}
