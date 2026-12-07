use std::path::Path;

use super::git_state_test_support::git;
use super::{finish_git_index_state, GitIndexSnapshot};

fn snapshot(dirty: Option<&[&str]>) -> GitIndexSnapshot {
    let dirty = dirty.map(|d| d.iter().map(|p| p.to_string()).collect());
    GitIndexSnapshot { head: "head1".into(), stamp: "old".into(), dirty, clear: false }
}

#[test]
fn finish_git_index_state_returns_the_dirty_set_then_a_full_writes_commit() {
    let failed = ["failed.rs".to_string()];
    // (row, git's dirty paths, the snapshot's dirty set, full, retries, the pairs)
    let rows: [(&str, Option<&'static [&'static str]>, Option<&[&str]>, bool, &[String], &[(&str, &str)]); 4] = [
        (
            "a full write: the sorted union under HEAD, then HEAD",
            Some(&["z.rs", "b.rs"]),
            Some(&["b.rs", "a.rs"]),
            true,
            &failed,
            &[
                ("indexed_dirty_paths", r#"{"commit":"head1","paths":["a.rs","b.rs","failed.rs","z.rs"]}"#),
                ("indexed_at_commit", "head1"),
            ],
        ),
        (
            "a partial write: the set under the stamp it started with, no commit",
            Some(&[]),
            Some(&["a.rs"]),
            false,
            &[],
            &[("indexed_dirty_paths", r#"{"commit":"old","paths":["a.rs"]}"#)],
        ),
        ("no dirty set: nothing", Some(&[]), None, true, &[], &[]),
        ("git cannot answer: nothing", None, Some(&["a.rs"]), true, &[], &[]),
    ];
    for (row, now, dirty, full, retries, expected) in rows {
        let pairs = finish_git_index_state(&git("h", now), Path::new("/r"), &snapshot(dirty), full, retries);
        let pairs: Vec<(&str, &str)> = pairs.iter().map(|(key, value)| (*key, value.as_str())).collect();
        assert_eq!(pairs, expected, "{row}");
    }
}
