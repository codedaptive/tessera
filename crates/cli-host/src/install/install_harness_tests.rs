mod integration {
    use super::super::{
        harness::Harness, install_env::InstallEnv, install_harness::install_harness, install_location::InstallLocation,
        install_manifest::InstallManifest, install_mode::InstallMode,
    };
    use shared::test_support::TempDir;

    #[test]
    fn zit_mode_decides_the_steps_and_a_failed_step_does_not_stop_the_other() {
        let t = TempDir::new("install-harness");
        let env = InstallEnv { home: t.join("home"), path: None, xdg_state_home: None, current_exe: t.join("exe"), cwd: t.join("project"), interactive: false };
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let mut out = Vec::new();
        let errors = install_harness(&env, Harness::Codex, (InstallMode::Mcp, InstallLocation::Global), &t.join("bin/tessera"), &mut manifest, &mut out);
        assert!(errors.is_empty());
        assert!(t.join("home/.codex/config.toml").exists() && !t.join("home/.agents").exists());
        std::fs::write(t.join("home/.claude.json"), "[]").unwrap();
        let errors = install_harness(&env, Harness::Claude, (InstallMode::Both, InstallLocation::Global), &t.join("bin/tessera"), &mut manifest, &mut out);
        assert_eq!(errors.len(), 1);
        assert!(t.join("home/.claude/skills/tessera/SKILL.md").exists());
        assert_eq!(std::fs::read_to_string(t.join("home/.claude.json")).unwrap(), "[]");
    }
}
