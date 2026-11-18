mod integration {
    use super::super::{item_kind::ItemKind, manifest_item::ManifestItem, remove_item::remove_item};
    use shared::test_support::TempDir;
    use std::os::unix::fs::symlink;

    #[test]
    fn zit_inaccessible_item_is_an_error_not_gone() {
        use std::os::unix::fs::PermissionsExt;
        let t = TempDir::new("inaccessible-item");
        let dir = t.join("private");
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("binary");
        std::fs::write(&path, b"x").unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::symlink_metadata(&path).is_ok() {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
            return;
        }
        let mut out = Vec::new();
        let result = remove_item(&ManifestItem::new(ItemKind::Binary, &path), &mut out);
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(result.is_err(), "metadata permission error must not be treated as gone");
        assert!(path.exists());
    }

    #[test]
    fn zit_file_removal_requires_matching_digest() {
        let t = TempDir::new("remove-digest");
        for (kind, name) in [(ItemKind::Binary, "binary"), (ItemKind::Skill, "skill")] {
            for (index, digest) in [None, Some("fnv1a64:af63dc4c8601ec8c"), Some("fnv1a64:af63f54c86021707")].into_iter().enumerate() {
                let path = t.join(&format!("{name}-{index}"));
                std::fs::write(&path, b"x").unwrap();
                let item = ManifestItem { digest: digest.map(str::to_owned), ..ManifestItem::new(kind, &path) };
                let mut out = Vec::new();
                remove_item(&item, &mut out).unwrap();
                assert_eq!(path.exists(), index != 2);
                if index != 2 { assert!(String::from_utf8(out).unwrap().contains("changed since install")); }
            }
        }
    }

    #[test]
    fn zit_removes_only_what_is_still_as_placed() {
        let t = TempDir::new("remove-item");
        let mut out = Vec::new();
        std::fs::write(t.join("binary"), b"x").unwrap();
        remove_item(&ManifestItem { digest: Some("fnv1a64:af63f54c86021707".into()), ..ManifestItem::new(ItemKind::Binary, &t.join("binary")) }, &mut out).unwrap();
        assert!(!t.join("binary").exists());
        symlink(t.join("elsewhere"), t.join("link")).unwrap();
        let link = ManifestItem { target: Some(t.join("binary")), ..ManifestItem::new(ItemKind::Link, &t.join("link")) };
        remove_item(&link, &mut out).unwrap();
        assert!(std::fs::symlink_metadata(t.join("link")).is_ok());
        std::fs::create_dir_all(t.join("dir/inner")).unwrap();
        remove_item(&ManifestItem::new(ItemKind::Dir, &t.join("dir")), &mut out).unwrap();
        assert!(t.join("dir").is_dir());
        remove_item(&ManifestItem::new(ItemKind::Dir, &t.join("dir/inner")), &mut out).unwrap();
        assert!(!t.join("dir/inner").exists());
        std::fs::create_dir(t.join("skill")).unwrap();
        remove_item(&ManifestItem::new(ItemKind::Skill, &t.join("skill")), &mut out).unwrap();
        assert!(t.join("skill").is_dir());
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.matches("changed since install").count(), 2);
        assert!(text.contains(&format!("left {}: not empty", t.join("dir").display())));
    }
}
