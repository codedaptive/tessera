use super::package_manager_prefix::package_manager_prefix;
use std::path::Path;

#[test]
fn zut_package_prefix_requires_path_components() {
    for (path, expected) in [
        ("/opt/homebrew/bin/tessera", Some("/opt/homebrew")),
        ("/usr/local/bin/tessera", Some("/usr/local")),
        ("/usr/localx/bin/tessera", None),
        ("/opt/homebrewed/bin/tessera", None),
        ("/home/user/tessera", None),
    ] { assert_eq!(package_manager_prefix(Path::new(path)), expected); }
}
