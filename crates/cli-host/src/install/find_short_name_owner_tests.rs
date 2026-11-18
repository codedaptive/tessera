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
        assert_eq!(find_short_name_owner(&path, "ts", &[t.join("ours-alias")], &t.join("one")), Some(t.join("three/ts")));
        assert_eq!(find_short_name_owner(&path, "ts", &[t.join("ours-alias"), t.join("three/ts")], &t.join("one")), None);
    }

    #[test]
    fn zit_empty_path_entries_resolve_to_cwd() {
        let t = TempDir::new("short-owner-empty-path");
        std::fs::write(t.join("ts"), b"foreign").unwrap();
        std::fs::set_permissions(t.join("ts"), std::fs::Permissions::from_mode(0o755)).unwrap();
        for path in [":/x", "/x:", "/x::/y", ""] {
            assert_eq!(find_short_name_owner(path, "ts", &[], &t.join("")), Some(t.join("ts")), "{path:?}");
        }
    }

    #[test]
    fn zit_relative_path_entries_resolve_against_cwd() {
        let t = TempDir::new("short-owner-relative-path");
        std::fs::create_dir(t.join("bin")).unwrap();
        std::fs::write(t.join("ts"), b"cwd").unwrap();
        std::fs::write(t.join("bin/ts"), b"bin").unwrap();
        for path in ["ts", "bin/ts"] {
            std::fs::set_permissions(t.join(path), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        for (path, expected) in [(".", t.join("ts")), ("bin", t.join("bin/ts"))] {
            let owner = find_short_name_owner(path, "ts", &[], &t.join("")).unwrap();
            assert_eq!(std::fs::canonicalize(owner).unwrap(), std::fs::canonicalize(expected).unwrap());
        }
    }
}
