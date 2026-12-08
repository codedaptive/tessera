//! A key-refused database is detected only in the requested folder.

mod integration {
    use super::super::has_key_refused_db_file_in;
    use crate::test_dir::TestDir;

    #[test]
    fn zit_probes_the_requested_folder() {
        let root = TestDir::new("key-refused-in");
        std::fs::create_dir(root.join("idx")).unwrap();
        std::fs::write(root.join("idx/tessera.db"), b"hello").unwrap();
        for (folder, expected) in [(Some("idx"), true), (None, false), (Some(".codegraph"), false)] {
            assert_eq!(
                has_key_refused_db_file_in(root.path(), folder),
                expected,
                "{folder:?}"
            );
            if !expected {
                assert!(!root.join(".codegraph").exists(), "{folder:?}");
            }
        }
    }
}
