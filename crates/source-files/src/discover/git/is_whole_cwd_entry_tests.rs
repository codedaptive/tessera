use crate::extract::discover::is_whole_cwd_entry;

#[test]
fn matches_only_the_self_entries() {
    assert!(is_whole_cwd_entry("./") && is_whole_cwd_entry(".") && is_whole_cwd_entry(""));
    assert!(!is_whole_cwd_entry("src/") && !is_whole_cwd_entry(".git/"));
}
