use super::indexes_path;
use std::path::Path;

#[test]
fn zut_indexes_path() {
    for (rel, expected) in [
        ("src/a.rs", true),
        ("pkg/mod.py", true),
        ("src/asset.xiuasset", false),
    ] {
        assert_eq!(indexes_path(Path::new("/repo"), rel), expected, "{rel}");
    }
}
