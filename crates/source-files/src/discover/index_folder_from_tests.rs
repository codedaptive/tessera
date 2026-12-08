use std::ffi::OsStr;

use crate::discover::index_folder_from;

#[test]
fn names_the_index_folder_a_codegraph_dir_value_sets() {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rows: Vec<(&str, Option<&OsStr>, &str)> = vec![
        ("unset", None, ".codegraph"),
        ("plain name", Some(OsStr::new(".idx")), ".idx"),
        ("plain sibling-style name", Some(OsStr::new(".codegraph-wsl")), ".codegraph-wsl"),
        ("slash path", Some(OsStr::new("a/b")), ".codegraph"),
        ("backslash path", Some(OsStr::new("a\\b")), ".codegraph"),
        ("empty", Some(OsStr::new("")), ".codegraph"),
        ("dot", Some(OsStr::new(".")), ".codegraph"),
        ("dot dot", Some(OsStr::new("..")), ".codegraph"),
    ];
    #[cfg(unix)]
    rows.push((
        "non-UTF-8, read lossily",
        Some(<OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"ix\xff")),
        "ix\u{FFFD}",
    ));
    for (row, value, expected) in rows {
        assert_eq!(index_folder_from(value), expected, "row {row:?}");
    }
}
