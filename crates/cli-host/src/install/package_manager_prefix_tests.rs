use super::package_manager_prefix::package_manager_prefix;
use std::path::Path;

#[test]
fn zut_package_prefix_requires_path_components() {
    for (path, expected) in [
        ("/opt/homebrew/bin/ccting", Some("/opt/homebrew")),
        ("/usr/local/bin/ccting", Some("/usr/local")),
        ("/usr/localx/bin/ccting", None),
        ("/opt/homebrewed/bin/ccting", None),
        ("/home/user/ccting", None),
    ] { assert_eq!(package_manager_prefix(Path::new(path)), expected); }
}
