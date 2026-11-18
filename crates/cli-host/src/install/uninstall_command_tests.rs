mod integration {
    use super::super::test_support::{read, Fixture};
    use serde_json::{json, Value};

    #[test]
    fn zit_uninstall_removes_only_placed_items_and_preserves_config() {
        let f = Fixture::new(); f.dir(".claude"); f.dir(".codex"); f.dir(".cursor");
        f.write(".claude/skills/other/keep", "keep");
        f.write(".local/state/tessera/other", "state");
        let claude = "{\"keep\":1,\"mcpServers\":{\"other\":{\"command\":\"other\"}}}";
        let codex = "[other]\nvalue = 1\n";
        f.write(".claude.json", claude); f.write(".codex/config.toml", codex);
        assert_eq!(f.install(&["-y"], "").0, 0);
        assert_eq!(f.uninstall(&["-y"]).0, 0);
        for path in [".local/bin/tessera", ".local/bin/tessera-botLink", ".local/bin/ts", ".claude/skills/tessera/SKILL.md", ".agents/skills/tessera/SKILL.md", ".cursor/skills/tessera/SKILL.md", ".cursor/mcp.json", ".local/state/tessera/install.json"] {
            assert!(std::fs::symlink_metadata(f.home(path)).is_err(), "still present: {path}");
        }
        assert_eq!(serde_json::from_str::<Value>(&read(f.home(".claude.json"))).unwrap(), serde_json::from_str::<Value>(claude).unwrap());
        assert_eq!(read(f.home(".codex/config.toml")), codex);
        assert!(f.home(".claude").is_dir());
        assert_eq!(read(f.home(".claude/skills/other/keep")), "keep");
        assert_eq!(read(f.home(".local/state/tessera/other")), "state");
    }

    #[test]
    fn zit_uninstall_preserves_changed_entries_and_links() {
        let f = Fixture::new(); f.dir(".claude");
        assert_eq!(f.install(&["-y"], "").0, 0);
        let mut config: Value = serde_json::from_str(&read(f.home(".claude.json"))).unwrap();
        config["mcpServers"]["codegraph"] = json!({"command":"/foreign", "args":["serve", "--mcp"]});
        f.write(".claude.json", &serde_json::to_string(&config).unwrap());
        std::fs::remove_file(f.home(".local/bin/ts")).unwrap();
        f.write(".local/bin/ts", "replacement");
        let (code, out, _) = f.uninstall(&["-y"]);
        assert_eq!(code, 0);
        assert_eq!(read(f.home(".local/bin/ts")), "replacement");
        assert_eq!(serde_json::from_str::<Value>(&read(f.home(".claude.json"))).unwrap()["mcpServers"]["codegraph"]["command"], "/foreign");
        assert!(out.to_lowercase().contains("skip") || out.to_lowercase().contains("changed"));
    }

    #[test]
    fn zit_no_manifest_does_not_touch_foreign_files() {
        let f = Fixture::new(); f.write(".local/bin/tessera", "foreign");
        let (code, out, _) = f.uninstall(&["-y"]);
        assert_eq!(code, 0); assert!(out.to_lowercase().contains("nothing"));
        assert_eq!(read(f.home(".local/bin/tessera")), "foreign");
    }

    #[test]
    fn zit_uninstall_help_names_options() {
        let f = Fixture::new();
        let (code, out, _) = f.uninstall(&["--help"]);
        assert_eq!(code, 0); assert!(out.contains("uninstall")); assert!(out.contains("--yes"));
    }
}
