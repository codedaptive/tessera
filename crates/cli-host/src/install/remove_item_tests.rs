mod integration {
    use super::super::{item_kind::ItemKind, manifest_item::ManifestItem, remove_item::remove_item};
    use shared::test_support::TempDir;
    use std::os::unix::fs::symlink;

    #[test]
    fn zit_removes_only_what_is_still_as_placed() {
        let t = TempDir::new("remove-item");
        let mut out = Vec::new();
        std::fs::write(t.join("binary"), b"x").unwrap();
        remove_item(&ManifestItem::new(ItemKind::Binary, &t.join("binary")), &mut out).unwrap();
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
