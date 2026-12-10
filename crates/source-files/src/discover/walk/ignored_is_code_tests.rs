use crate::discover::ignored_is_code;

#[test]
fn classifies_ignored_files_and_folders() {
    for (path, by_default, expected) in [
        ("gen/", false, true), ("node_modules/", true, false), ("a.rs", true, true),
        ("a.json", false, false), ("Makefile", false, false),
    ] {
        assert_eq!(ignored_is_code(path, by_default), expected, "{path}, default={by_default}");
    }
}
