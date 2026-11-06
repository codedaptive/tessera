use super::classify_path::classify_path;
use super::engine_test_support::put;
use ::repo_state::engine::path_change::PathChange;
use ::source_files::hash_content;
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn each_verdict_from_disk_and_the_record() {
    let root = temp_dir("classify-path");
    put(&root, "same.rs", "fn same() {}\n");
    put(&root, "edited.rs", "fn edited() {}\n");
    put(&root, "new.rs", "fn new() {}\n");
    std::fs::create_dir_all(root.join("folder.rs")).unwrap();
    let same = hash_content("fn same() {}\n");
    let old = hash_content("fn before() {}\n");
    let classify = |path, hash: Option<&str>, in_scope| classify_path(&root, path, hash, in_scope);
    assert_eq!(classify("same.rs", Some(&same), true), PathChange::Unchanged);
    assert_eq!(classify("edited.rs", Some(&old), true), PathChange::Modified);
    assert_eq!(classify("new.rs", None, true), PathChange::Added);
    assert_eq!(classify("missing.rs", Some(&old), true), PathChange::Removed);
    assert_eq!(classify("missing.rs", None, true), PathChange::Absent);
    assert_eq!(classify("same.rs", Some(&same), false), PathChange::Removed, "excluded now");
    assert_eq!(classify("new.rs", None, false), PathChange::Absent);
    assert!(matches!(classify("folder.rs", Some(&old), true), PathChange::Unreadable(_)));
}
