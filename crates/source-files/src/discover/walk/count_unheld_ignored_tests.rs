use std::collections::{BTreeSet, HashSet};
use std::fs;

use crate::discover::{count_unheld_ignored, ScanSkipStats};
use shared::test_repo::TempDir;

#[test]
fn splits_pruned_entries_and_accumulates_counts() {
    let tree = TempDir::new("count-unheld-ignored-split");
    for path in ["gen/keep.rs", "gen/a.json", "gen/b.zig", "gen/sub/c.txt"] {
        fs::create_dir_all(tree.path.join(path).parent().unwrap()).unwrap();
        fs::write(tree.path.join(path), "x").unwrap();
    }
    let cases: &[(&str, &[&str], &[&str], bool, (usize, usize, usize), (usize, usize, usize))] = &[
        ("top-level", &["node_modules/", "gen/", "x.rs", "y.json"], &[], false, (0, 0, 0), (4, 2, 2)),
        ("readmitted user", &["gen/"], &["gen/keep.rs"], false, (0, 0, 0), (3, 2, 1)),
        ("readmitted default", &["gen/"], &["gen/keep.rs"], true, (0, 0, 0), (3, 1, 2)),
        ("accumulate", &["gen/"], &["gen/keep.rs"], false, (5, 2, 3), (8, 4, 4)),
    ];
    for (name, pruned, held, default_gen, initial, expected) in cases {
        let pruned: BTreeSet<String> = pruned.iter().map(|s| s.to_string()).collect();
        let held: HashSet<String> = held.iter().map(|s| s.to_string()).collect();
        let mut stats = ScanSkipStats {
            ignored_paths: initial.0, ignored_code: initial.1, ignored_data: initial.2, ..Default::default()
        };
        count_unheld_ignored(&tree.path, &pruned, &held, ".ccting", &|rel| rel == "node_modules/" || (*default_gen && rel == "gen/"), &mut stats);
        assert_eq!((stats.ignored_paths, stats.ignored_code, stats.ignored_data), *expected, "{name}");
    }
}
