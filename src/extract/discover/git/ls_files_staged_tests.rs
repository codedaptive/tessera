use std::fs;

use crate::extract::discover::ls_files_staged;
use crate::extract::discover::run_git;

#[test]
fn lists_tracked_entries_with_modes_and_none_outside_git() {
    let root = std::env::temp_dir().join(format!("tessera-staged-{}", std::process::id()));
    fs::create_dir_all(root.join("repo")).unwrap();
    fs::write(root.join("repo/a.ts"), "x").unwrap();
    run_git(&root.join("repo"), &["init", "-q"]).unwrap();
    run_git(&root.join("repo"), &["add", "a.ts"]).unwrap();
    let out = ls_files_staged(&root.join("repo")).unwrap();
    assert!(out.starts_with("100644 ") && out.contains("\ta.ts\0"), "{out}");
    fs::remove_dir_all(&root).unwrap();
}
