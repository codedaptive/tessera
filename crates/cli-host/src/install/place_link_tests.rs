mod integration {
    use super::super::{install_manifest::InstallManifest, item_kind::ItemKind, place_link::place_link};
    use shared::test_support::TempDir;

    #[test]
    fn zit_repointed_link_is_not_replaced() {
        let t = TempDir::new("repointed-link");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let link = t.join("bin/ts");
        let mut out = Vec::new();
        place_link(&link, &t.join("original"), &mut manifest, &mut out).unwrap();
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(t.join("user-target"), &link).unwrap();
        out.clear();
        place_link(&link, &t.join("new-target"), &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read_link(&link).unwrap(), t.join("user-target"));
        assert!(String::from_utf8(out).unwrap().contains(&format!("skipped {}: changed since install", link.display())));
    }

    #[test]
    fn zit_links_relinks_its_own_and_leaves_foreign_files() {
        let t = TempDir::new("place-link");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let link = t.join("bin/ts");
        let mut out = Vec::new();
        place_link(&link, &t.join("one"), &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read_link(&link).unwrap(), t.join("one"));
        let recorded = manifest.items.iter().find(|item| item.kind == ItemKind::Link).unwrap();
        assert_eq!((recorded.path.clone(), recorded.target.clone()), (link.clone(), Some(t.join("one"))));
        place_link(&link, &t.join("two"), &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read_link(&link).unwrap(), t.join("two"));
        let other = t.join("bin/other");
        std::fs::write(&other, b"mine").unwrap();
        place_link(&other, &t.join("two"), &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read(&other).unwrap(), b"mine");
        std::fs::remove_file(&link).unwrap();
        std::fs::write(&link, b"replaced").unwrap();
        place_link(&link, &t.join("two"), &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read(&link).unwrap(), b"replaced");
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.matches("was not placed by install").count(), 1);
        assert!(text.contains(&format!("skipped {}: it exists and was not placed by install", other.display())));
        assert!(text.contains(&format!("skipped {}: changed since install", link.display())));
    }
}
