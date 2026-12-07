use std::collections::BTreeSet;

use crate::discover::collapse_ignored_listing;

#[test]
fn collapse_ignored_listing_keeps_only_counted_entries() {
    let cases: &[(&str, &[&str], &[&str])] = &[
        (
            "flat entries with trailing slashes",
            &["flat/", "flat/a.tmp/", "flat/b.tmp/", "top.log/"],
            &["flat/a.tmp/", "flat/b.tmp/", "top.log/"],
        ),
        ("matched folder", &["build/"], &["build/"]),
        ("nested", &["a/", "a/b/", "a/b/c.log"], &["a/b/c.log"]),
        (
            "metadata components and duplicates",
            &[".codegraph/", ".codegraph-wsl/x", "sub/.git/x", "keep.log", "keep.log"],
            &["keep.log"],
        ),
        ("empty", &[], &[]),
        ("shared prefix sibling", &["a/", "ab/x"], &["a/", "ab/x"]),
    ];
    for (name, entries, expected) in cases {
        let expected: BTreeSet<String> = expected.iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(collapse_ignored_listing(entries.iter().copied()), expected, "{name}");
    }
}
