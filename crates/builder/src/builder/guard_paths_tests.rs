use std::path::Path;

use super::guard_paths::guard_paths;
use super::{RefusalReason, RefusedPath};

// Every row is refused before the filesystem or git is read, so the root need not exist.
#[test]
fn absolute_and_parent_dir_paths_are_refused_as_outside_the_root() {
    let rows = ["/abs/a.rs", "../a.rs", "src/../../a.rs", "src/../a.rs", "./src/../a.rs"];
    for path in rows {
        let (accepted, refused) = guard_paths(Path::new("/no/such/root"), &[path.to_string()], None);
        assert_eq!(accepted, Vec::<String>::new(), "{path}");
        assert_eq!(refused, [RefusedPath { path: path.into(), reason: RefusalReason::OutsideRoot }], "{path}");
    }
    let all: Vec<String> = rows.iter().map(|path| path.to_string()).collect();
    let (accepted, refused) = guard_paths(Path::new("/no/such/root"), &all, None);
    assert_eq!(accepted, Vec::<String>::new());
    let echoed: Vec<&str> = refused.iter().map(|refusal| refusal.path.as_str()).collect();
    assert_eq!(echoed, ["/abs/a.rs", "../a.rs", "src/../../a.rs", "src/../a.rs", "./src/../a.rs"]);
}
