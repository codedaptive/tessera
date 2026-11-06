use std::fs;

use crate::extract::discover::list_ignored_dirs;
use crate::extract::discover::run_git;

#[test]
fn lists_the_repos_ignored_folders_and_nothing_outside_git() {
    let root = std::env::temp_dir().join(format!("tessera-list-ignored-{}", std::process::id()));
    fs::create_dir_all(root.join("repo/repos/a")).unwrap();
    fs::write(root.join("repo/repos/a/a.ts"), "x").unwrap();
    fs::write(root.join("repo/.gitignore"), "/repos/\n").unwrap();
    run_git(&root.join("repo"), &["init", "-q"]).unwrap();
    assert_eq!(list_ignored_dirs(&root.join("repo")), ["repos/"]);
    fs::remove_dir_all(&root).unwrap();
}
