mod integration {
    use super::super::test_support::{read, Fixture};
    use std::os::unix::fs::PermissionsExt;
    use serde_json::{json, Value};

    #[test]
    fn zit_places_executable_symlinks_and_manifest() {
        let f = Fixture::new();
        assert_eq!(f.install(&["-y"], "").0, 0);
        let binary = f.home(".local/bin/tessera");
        assert_eq!(std::fs::read(&binary).unwrap(), b"tessera executable bytes");
        assert_ne!(std::fs::metadata(&binary).unwrap().permissions().mode() & 0o111, 0);
        for name in ["ts", "tessera-botLink"] {
            let link = f.home(&format!(".local/bin/{name}"));
            assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
            let target = std::fs::read_link(&link).unwrap();
            assert_eq!(std::fs::canonicalize(link.parent().unwrap().join(target)).unwrap(), binary);
        }
        let manifest: Value = serde_json::from_str(&read(f.home(".local/state/tessera/install.json"))).unwrap();
        let items = manifest["items"].as_array().unwrap();
        let has = |kind: &str, path: &str, target: Option<&str>| {
            items.iter().any(|item| item["kind"] == kind && item["path"] == path && target.is_none_or(|t| item["target"] == t))
        };
        let binary = binary.to_str().unwrap();
        assert!(has("binary", binary, None), "no binary item: {manifest}");
        for name in ["ts", "tessera-botLink"] {
            let link = f.home(&format!(".local/bin/{name}"));
            assert!(has("link", link.to_str().unwrap(), Some(binary)), "no link item for {name}: {manifest}");
        }
    }

    #[test]
    fn zit_dangling_json_config_reports_error() {
        let f = Fixture::new();
        f.dir(".claude");
        let path = f.home(".claude.json");
        let target = f.home("missing-config");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let (code, _, err) = f.install(&["-y", "--target", "claude", "--mode", "mcp"], "");
        assert_eq!(code, 1, "{err}");
        assert!(!err.is_empty());
        assert_eq!(std::fs::read_link(&path).unwrap(), target);
        assert!(!target.exists());
    }

    #[test]
    fn zit_no_place_and_package_prefixes_skip_binary_copy() {
        for (exe, args, message) in [(None, vec!["-y", "--no-place"], "skip"), (Some("/opt/homebrew/bin/tessera"), vec!["-y"], "/opt/homebrew"), (Some("/usr/local/bin/tessera"), vec!["-y"], "/usr/local")] {
            let mut f = Fixture::new();
            if let Some(exe) = exe { f.env.current_exe = exe.into(); }
            let (code, out, _) = f.install(&args, "");
            assert_eq!(code, 0);
            assert!(out.to_lowercase().contains(message));
            assert!(!f.home(".local/bin/tessera").exists());
            assert!(std::fs::symlink_metadata(f.home(".local/bin/tessera-botLink")).is_err());
        }
    }

    #[test]
    fn zit_existing_unowned_binary_is_preserved() {
        let f = Fixture::new();
        f.write(".local/bin/tessera", "foreign binary");
        let (code, out, _) = f.install(&["-y"], "");
        assert_eq!(code, 0);
        assert_eq!(read(f.home(".local/bin/tessera")), "foreign binary");
        assert!(out.to_lowercase().contains("skip"));
    }

    #[test]
    fn zit_short_name_conflict_and_force_respect_existing_local_file() {
        for force in [false, true] {
            let mut f = Fixture::new();
            std::fs::create_dir(f.temp.join("path")).unwrap();
            let foreign = f.temp.join("path/ts");
            std::fs::write(&foreign, b"foreign").unwrap();
            std::fs::set_permissions(&foreign, std::fs::Permissions::from_mode(0o755)).unwrap();
            f.env.path = Some(f.temp.join("path").display().to_string());
            let args = if force { vec!["-y", "--short-name"] } else { vec!["-y"] };
            let (code, out, _) = f.install(&args, "");
            assert_eq!(code, 0);
            let link = f.home(".local/bin/ts");
            if force {
                assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
                assert_eq!(std::fs::read_link(&link).unwrap(), f.home(".local/bin/tessera"));
            }
            else { assert!(std::fs::symlink_metadata(link).is_err()); assert!(out.contains("--short-name")); }
        }
        let f = Fixture::new();
        f.write(".local/bin/ts", "mine");
        assert_eq!(f.install(&["-y", "--short-name"], "").0, 0);
        assert_eq!(read(f.home(".local/bin/ts")), "mine");
    }

    #[test]
    fn zit_path_note_only_when_bin_is_not_on_path() {
        for on_path in [false, true] {
            let mut f = Fixture::new();
            if on_path { f.env.path = Some(f.home(".local/bin").display().to_string()); }
            let (code, out, _) = f.install(&["-y"], "");
            assert_eq!(code, 0);
            let note = out.lines().any(|line| line.contains("PATH") && line.contains(&f.home(".local/bin").display().to_string()));
            assert_eq!(note, !on_path);
        }
    }

    #[test]
    fn zit_detected_harnesses_default_to_both_and_preserve_json() {
        let f = Fixture::new();
        f.dir(".claude"); f.dir(".codex");
        f.write(".claude.json", "{\"first\":1,\"last\":2}");
        assert_eq!(f.install(&["-y"], "").0, 0);
        let skill = read(f.home(".claude/skills/tessera/SKILL.md"));
        assert!(skill.contains("name: tessera") && skill.contains("codegraph_explore"));
        assert!(f.home(".agents/skills/tessera/SKILL.md").exists());
        assert!(!f.home(".cursor").exists());
        let raw = read(f.home(".claude.json"));
        assert!(raw.find("first").unwrap() < raw.find("last").unwrap());
        let config: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(config["first"], 1); assert_eq!(config["last"], 2);
        assert_eq!(config["mcpServers"]["codegraph"], json!({"command": f.home(".local/bin/tessera").to_str().unwrap(), "args": ["serve", "--mcp"]}));
        let codex = read(f.home(".codex/config.toml"));
        let block = codex.split("[mcp_servers.codegraph]\n").nth(1).unwrap().split("\n[").next().unwrap();
        assert!(block.lines().any(|line| line == format!("command = \"{}\"", f.home(".local/bin/tessera").display())));
        assert!(block.lines().any(|line| line == "args = [\"serve\", \"--mcp\"]"));
    }

    #[test]
    fn zit_cursor_and_target_modes() {
        for mode in ["skill", "mcp"] {
            let f = Fixture::new(); f.dir(".claude"); f.dir(".codex"); f.dir(".cursor");
            assert_eq!(f.install(&["-y", "--target", "cursor", "--mode", mode], "").0, 0);
            assert_eq!(f.home(".cursor/skills/tessera/SKILL.md").exists(), mode == "skill");
            assert_eq!(f.home(".cursor/mcp.json").exists(), mode == "mcp");
            assert!(!f.home(".claude.json").exists());
            assert!(!f.home(".agents/skills/tessera/SKILL.md").exists());
        }
        let f = Fixture::new(); f.dir(".claude"); f.dir(".codex");
        assert_eq!(f.install(&["-y", "--target", "codex"], "").0, 0);
        assert!(f.home(".agents/skills/tessera/SKILL.md").exists());
        assert!(!f.home(".claude/skills/tessera/SKILL.md").exists());
        let f = Fixture::new();
        let (code, out, _) = f.install(&["-y", "--target", "cursor"], "");
        assert_eq!(code, 0); assert!(out.to_lowercase().contains("skip"));
        let (code, _, err) = f.install(&["-y", "--target", "bogus"], "");
        assert_eq!(code, 1); assert!(err.contains("error: unknown harness 'bogus' (known: claude, codex, cursor)"));
    }

    #[test]
    fn zit_local_claude_config_uses_project_not_home() {
        let f = Fixture::new(); f.dir(".claude");
        assert_eq!(f.install(&["-y", "--target", "claude", "--location", "local"], "").0, 0);
        assert!(f.env.cwd.join(".claude/skills/tessera/SKILL.md").exists());
        let config: Value = serde_json::from_str(&read(f.env.cwd.join(".mcp.json"))).unwrap();
        assert_eq!(config["mcpServers"]["codegraph"]["args"], json!(["serve", "--mcp"]));
        assert!(!f.home(".claude.json").exists());
    }

    #[test]
    fn zit_foreign_entries_and_skills_are_never_replaced() {
        let f = Fixture::new(); f.dir(".claude"); f.dir(".codex");
        let claude = "{\"mcpServers\":{\"codegraph\":{\"command\":\"/opt/homebrew/bin/codegraph\",\"args\":[\"serve\",\"--mcp\"]}}}";
        let codex = "[mcp_servers.codegraph]\ncommand = \"/foreign\"\nargs = [\"serve\", \"--mcp\"]\n";
        f.write(".claude.json", claude); f.write(".codex/config.toml", codex);
        let (code, out, _) = f.install(&["-y"], "");
        assert_eq!(code, 0); assert!(out.to_lowercase().contains("skip"));
        assert_eq!(serde_json::from_str::<Value>(&read(f.home(".claude.json"))).unwrap(), serde_json::from_str::<Value>(claude).unwrap());
        assert_eq!(read(f.home(".codex/config.toml")), codex);
        assert!(f.home(".claude/skills/tessera/SKILL.md").exists());
        let f = Fixture::new(); f.dir(".claude"); f.write(".claude/skills/tessera/SKILL.md", "foreign skill");
        let (code, out, _) = f.install(&["-y"], "");
        assert_eq!(code, 0); assert!(out.to_lowercase().contains("skip"));
        assert_eq!(read(f.home(".claude/skills/tessera/SKILL.md")), "foreign skill");
    }

    #[test]
    fn zit_reinstall_is_idempotent_and_replaces_owned_binary() {
        let f = Fixture::new(); f.dir(".claude"); f.dir(".codex");
        assert_eq!(f.install(&["-y"], "").0, 0);
        let manifest = read(f.home(".local/state/tessera/install.json"));
        std::fs::write(&f.env.current_exe, b"new version").unwrap();
        assert_eq!(f.install(&["-y"], "").0, 0);
        assert_eq!(std::fs::read(f.home(".local/bin/tessera")).unwrap(), b"new version");
        assert_eq!(read(f.home(".claude.json")).matches("\"codegraph\"").count(), 1);
        assert_eq!(read(f.home(".codex/config.toml")).matches("[mcp_servers.codegraph]").count(), 1);
        let mut before: Value = serde_json::from_str(&manifest).unwrap();
        let mut after: Value = serde_json::from_str(&read(f.home(".local/state/tessera/install.json"))).unwrap();
        let binary_digest = |value: &mut Value| {
            value["items"].as_array_mut().unwrap().iter_mut().find(|item| item["kind"] == "binary").unwrap().as_object_mut().unwrap().remove("digest").unwrap()
        };
        assert_ne!(binary_digest(&mut before), binary_digest(&mut after));
        assert_eq!(after, before);
    }

    #[test]
    fn zit_absolute_xdg_state_home_hosts_manifest() {
        let mut f = Fixture::new();
        f.env.xdg_state_home = Some(f.temp.join("xdg").display().to_string());
        assert_eq!(f.install(&["-y"], "").0, 0);
        assert!(f.temp.join("xdg/tessera/install.json").exists());
        assert!(!f.home(".local/state/tessera/install.json").exists());
    }

    #[test]
    fn zit_interactive_picker_confirms_detected_both() {
        let mut f = Fixture::new(); f.dir(".claude"); f.dir(".codex"); f.env.interactive = true;
        assert_eq!(f.install(&[], "\n\n").0, 0);
        assert!(f.home(".claude/skills/tessera/SKILL.md").exists());
        assert!(f.home(".agents/skills/tessera/SKILL.md").exists());
        assert!(f.home(".claude.json").exists());
        assert!(f.home(".codex/config.toml").exists());
    }

    #[test]
    fn zit_install_help_names_options() {
        let f = Fixture::new();
        let (code, out, _) = f.install(&["--help"], "");
        assert_eq!(code, 0);
        for text in ["install", "--target", "--mode", "--location", "--no-place", "--short-name"] { assert!(out.contains(text), "missing {text}"); }
    }
}
