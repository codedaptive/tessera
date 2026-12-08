//! Initialization is checked in the requested folder.

mod integration {
    use super::super::is_initialized_in;
    use crate::test_dir::TestDir;
    use crate::Store;

    #[test]
    fn zit_checks_the_requested_folder() {
        for (built, checked, expected) in [
            (".codegraph", "idx", false),
            (".codegraph", ".codegraph", true),
            ("idx", "idx", true),
        ] {
            let root = TestDir::new("initialized-in");
            let store = Store::open_writer(&root.join(built).join("tessera.db")).unwrap();
            assert_eq!(
                is_initialized_in(root.path(), Some(checked)),
                expected,
                "built {built}, checked {checked}"
            );
            drop(store);
        }
    }
}
