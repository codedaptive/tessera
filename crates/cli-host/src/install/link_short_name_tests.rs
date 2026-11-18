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

    #[test]
    fn zit_empty_path_entry_skips_foreign_cwd_owner_unless_forced() {
        let t = TempDir::new("link-short-cwd");
        let cwd = t.join("cwd");
        std::fs::create_dir(&cwd).unwrap();
        std::fs::write(cwd.join("ts"), b"foreign").unwrap();
        std::fs::set_permissions(cwd.join("ts"), std::fs::Permissions::from_mode(0o755)).unwrap();
        let ours = t.join("exe");
        std::fs::write(&ours, b"ours").unwrap();
        let env = InstallEnv { home: t.join("home"), path: Some(":/x".into()), xdg_state_home: None, current_exe: ours.clone(), cwd, interactive: false };
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let mut out = Vec::new();
        let link = env.home.join(".local/bin/ts");
        link_short_name(&env, &ours, false, &mut manifest, &mut out).unwrap();
        assert!(std::fs::symlink_metadata(&link).is_err());
        assert!(String::from_utf8(out).unwrap().contains("--short-name"));
        link_short_name(&env, &ours, true, &mut manifest, &mut Vec::new()).unwrap();
        assert_eq!(std::fs::read_link(link).unwrap(), ours);
    }

    #[test]
    fn zit_unset_path_does_not_search_cwd() {
        let t = TempDir::new("link-short-unset");
        let cwd = t.join("cwd");
        std::fs::create_dir(&cwd).unwrap();
        std::fs::write(cwd.join("ts"), b"foreign").unwrap();
        std::fs::set_permissions(cwd.join("ts"), std::fs::Permissions::from_mode(0o755)).unwrap();
        let ours = t.join("exe");
        std::fs::write(&ours, b"ours").unwrap();
        let env = InstallEnv { home: t.join("home"), path: None, xdg_state_home: None, current_exe: ours.clone(), cwd, interactive: false };
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        link_short_name(&env, &ours, false, &mut manifest, &mut Vec::new()).unwrap();
        assert_eq!(std::fs::read_link(env.home.join(".local/bin/ts")).unwrap(), ours);
    }
}
