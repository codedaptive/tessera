use std::path::Path;

use super::git_changed_paths;
use super::git_state_test_support::git;

const STATUS: &str = "1 .M N... 100644 100644 100644 aaa bbb sub/a.rs\0\
2 R. N... 100644 100644 100644 aaa bbb R100 sub/new.rs\0sub/old.rs\0\
u UU N... 100644 100644 100644 100644 aaa bbb ccc sub/conflict.rs\0\
? sub/untracked file.rs\0\
1 .M N... 100644 100644 100644 aaa bbb sub/a.rs\0\
? other/outside.rs";

#[test]
fn every_kind_of_entry_gives_its_path_relative_to_the_root_once() {
    let paths = git_changed_paths(&git("h", "sub/", Some(STATUS)), Path::new("/r/sub")).unwrap();
    assert_eq!(paths, ["a.rs", "old.rs", "new.rs", "conflict.rs", "untracked file.rs"]);
}

#[test]
fn a_clean_tree_is_an_empty_list() {
    assert_eq!(git_changed_paths(&git("h", "", Some("")), Path::new("/r")), Some(Vec::new()));
}

#[test]
fn outside_git_there_is_no_answer() {
    assert_eq!(git_changed_paths(&git("h", "", None), Path::new("/r")), None);
}
