mod integration {
    use super::super::{install_env::InstallEnv, install_manifest::InstallManifest, item_kind::ItemKind, place_binary::place_binary};
    use shared::test_support::TempDir;
    use std::os::unix::fs::PermissionsExt;

    fn setup(t: &TempDir) -> (InstallEnv, InstallManifest) {
        std::fs::create_dir(t.join("home")).unwrap();
        std::fs::write(t.join("exe"), b"v1").unwrap();
        let env = InstallEnv { home: t.join("home"), path: None, xdg_state_home: None, current_exe: t.join("exe"), cwd: t.join("home"), interactive: false };
        (env, InstallManifest { path: t.join("state/install.json"), items: Vec::new() })
    }

    #[test]
    fn zit_places_an_executable_copy_and_replaces_only_its_own() {
        let t = TempDir::new("place-binary");
        let (env, mut manifest) = setup(&t);
        let target = t.join("home/.local/bin/tessera");
        let mut out = Vec::new();
        assert_eq!(place_binary(&env, false, &mut manifest, &mut out).unwrap(), Some(target.clone()));
        assert_eq!(std::fs::read(&target).unwrap(), b"v1");
        assert_eq!(std::fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o755);
        let kinds: Vec<_> = manifest.items.iter().map(|item| (item.kind, item.path.clone())).collect();
        assert_eq!(kinds, [(ItemKind::Dir, t.join("home/.local")), (ItemKind::Dir, t.join("home/.local/bin")), (ItemKind::Binary, target.clone())]);
        std::fs::write(t.join("exe"), b"v2").unwrap();
        assert_eq!(place_binary(&env, false, &mut manifest, &mut out).unwrap(), Some(target.clone()));
        assert_eq!(std::fs::read(&target).unwrap(), b"v2");
        assert_eq!(std::fs::read_dir(t.join("home/.local/bin")).unwrap().count(), 1);
        assert!(String::from_utf8(out).unwrap().contains(&format!("placed {}", target.display())));
    }

    #[test]
    fn zit_skips_no_place_and_a_target_it_did_not_place() {
        let t = TempDir::new("place-binary-skip");
        let (env, mut manifest) = setup(&t);
        let mut out = Vec::new();
        assert_eq!(place_binary(&env, true, &mut manifest, &mut out).unwrap(), None);
        assert!(!t.join("home/.local").exists());
        std::fs::create_dir_all(t.join("home/.local/bin")).unwrap();
        std::fs::write(t.join("home/.local/bin/tessera"), b"foreign").unwrap();
        assert_eq!(place_binary(&env, false, &mut manifest, &mut out).unwrap(), None);
        assert_eq!(std::fs::read(t.join("home/.local/bin/tessera")).unwrap(), b"foreign");
        assert!(manifest.items.is_empty());
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("--no-place") && text.contains("was not placed by install"));
    }
}
