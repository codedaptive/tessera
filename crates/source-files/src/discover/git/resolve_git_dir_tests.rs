use std::fs;

use crate::extract::discover::resolve_git_dir;

#[test]
fn finds_a_git_directory_a_pointer_file_or_nothing() {
    let root = std::env::temp_dir().join(format!("tessera-gitdir-{}", std::process::id()));
    fs::create_dir_all(root.join("repo/.git")).unwrap();
    fs::create_dir_all(root.join("wt")).unwrap();
    fs::write(root.join("wt/.git"), "gitdir: ../repo/.git/worktrees/wt\n").unwrap();
    fs::create_dir_all(root.join("plain")).unwrap();
    assert_eq!(resolve_git_dir(&root.join("repo")), Some(root.join("repo/.git")));
    assert_eq!(resolve_git_dir(&root.join("wt")), Some(root.join("wt").join("../repo/.git/worktrees/wt")));
    assert_eq!(resolve_git_dir(&root.join("plain")), None);
    fs::remove_dir_all(&root).unwrap();
}
