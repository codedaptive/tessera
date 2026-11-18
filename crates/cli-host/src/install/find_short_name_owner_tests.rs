mod integration {
    use super::super::find_short_name_owner::find_short_name_owner;
    use shared::test_support::TempDir;
    use std::os::unix::fs::{symlink, PermissionsExt};

    #[test]
    fn zit_finds_first_foreign_executable_skipping_ours_and_non_executable_files() {
        let t = TempDir::new("short-owner");
        for dir in ["one", "two", "three"] { std::fs::create_dir(t.join(dir)).unwrap(); }
        std::fs::write(t.join("one/ts"), b"ours").unwrap();
        std::fs::set_permissions(t.join("one/ts"), std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(t.join("two/ts"), b"not executable").unwrap();
        std::fs::write(t.join("three/ts"), b"foreign").unwrap();
        std::fs::set_permissions(t.join("three/ts"), std::fs::Permissions::from_mode(0o755)).unwrap();
        symlink(t.join("one/ts"), t.join("ours-alias")).unwrap();
        let path = format!(":{}:{}:{}:", t.join("one").display(), t.join("two").display(), t.join("three").display());
        assert_eq!(find_short_name_owner(&path, "ts", &[t.join("ours-alias")]), Some(t.join("three/ts")));
        assert_eq!(find_short_name_owner(&path, "ts", &[t.join("ours-alias"), t.join("three/ts")]), None);
    }
}
