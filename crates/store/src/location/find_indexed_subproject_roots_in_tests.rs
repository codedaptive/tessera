//! Subproject scans check the requested index folder.

mod integration {
    use super::super::{find_indexed_subproject_roots_in, SubprojectScanOptions};
    use crate::test_dir::TestDir;
    use crate::Store;

    #[test]
    fn zit_finds_subprojects_in_the_requested_folder() {
        let named = TestDir::new("subprojects-in-named");
        let default = TestDir::new("subprojects-in-default");
        let home = TestDir::new("subprojects-in-home");
        drop(Store::open_writer(&named.join("packages/api").join("idx").join("tessera.db")).unwrap());
        drop(Store::open_writer(&default.join("packages/api").join(".codegraph").join("tessera.db")).unwrap());
        for (row, root, folder, expected) in [
            ("named folder matches", &named, Some("idx"), vec![named.join("packages/api")]),
            ("named folder not default", &named, None, vec![]),
            ("default folder matches", &default, None, vec![default.join("packages/api")]),
            ("default folder not named", &default, Some("idx"), vec![]),
        ] {
            assert_eq!(
                find_indexed_subproject_roots_in(root.path(), Some(home.path()), SubprojectScanOptions::default(), folder),
                expected,
                "{row}"
            );
        }
    }
}
