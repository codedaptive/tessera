mod integration {
    use super::super::{install_env::InstallEnv, install_manifest::InstallManifest, link_short_name::link_short_name};
    use shared::test_support::TempDir;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn zit_a_foreign_ts_on_path_blocks_unless_forced_and_our_own_link_does_not() {
        let t = TempDir::new("link-short-name");
        std::fs::create_dir_all(t.join("other")).unwrap();
        std::fs::write(t.join("other/ts"), b"moreutils").unwrap();
        std::fs::set_permissions(t.join("other/ts"), std::fs::Permissions::from_mode(0o755)).unwrap();
        let bin = t.join("home/.local/bin");
        let path = format!("{}:{}", bin.display(), t.join("other").display());
        let env = InstallEnv { home: t.join("home"), path: Some(path), xdg_state_home: None, current_exe: t.join("exe"), cwd: t.join("home"), interactive: false };
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let ours = t.join("exe");
        std::fs::write(&ours, b"tessera").unwrap();
        std::fs::set_permissions(&ours, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut out = Vec::new();
        link_short_name(&env, &ours, false, &mut manifest, &mut out).unwrap();
        assert!(std::fs::symlink_metadata(bin.join("ts")).is_err());
        let text = String::from_utf8(std::mem::take(&mut out)).unwrap();
        assert!(text.contains(&t.join("other/ts").display().to_string()) && text.contains("--short-name"));
        link_short_name(&env, &ours, true, &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read_link(bin.join("ts")).unwrap(), ours);
        std::fs::remove_file(t.join("other/ts")).unwrap();
        link_short_name(&env, &ours, false, &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read_link(bin.join("ts")).unwrap(), ours);
    }
}
