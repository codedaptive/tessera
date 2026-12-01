//! Tests of `is_absent`: real files, folders and links in a temp folder.

use std::fs;
use std::os::unix::fs::symlink;

use repo_state::git::temp_dir;

use super::is_absent::is_absent;

#[test]
fn is_absent_is_true_only_where_lstat_finds_nothing() {
    let dir = temp_dir("is-absent");
    fs::write(dir.join("file"), "x").unwrap();
    symlink(dir.join("missing-target"), dir.join("dangling")).unwrap();
    let rows = [
        ("a missing path", "missing", true),
        ("a path through a file", "file/below", true),
        ("an existing file", "file", false),
        ("a dangling symlink", "dangling", false),
    ];
    for (name, rel, want) in rows {
        assert_eq!(is_absent(&dir.join(rel)), want, "{name}");
    }
}
