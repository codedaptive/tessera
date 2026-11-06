use std::fs;

use crate::extract::discover::collect_git_files;
use crate::extract::discover::run_git;
use crate::extract::discover::UniquePaths;

#[test]
fn lists_tracked_and_untracked_files_and_recurses_into_an_untracked_clone() {
    let root = std::env::temp_dir().join(format!("tessera-collect-git-{}", std::process::id()));
    fs::create_dir_all(root.join("sub/src")).unwrap();
    fs::write(root.join("tracked.ts"), "x").unwrap();
    fs::write(root.join("new.ts"), "x").unwrap();
    fs::write(root.join("sub/src/two.ts"), "x").unwrap();
    run_git(&root.join("sub"), &["init", "-q"]).unwrap();
    run_git(&root, &["init", "-q"]).unwrap();
    run_git(&root, &["add", "tracked.ts"]).unwrap();
    let (mut files, mut embedded) = (UniquePaths::default(), Vec::new());
    collect_git_files(&root, "", &mut files, &mut embedded, None).unwrap();
    let mut listed = files.order.clone();
    listed.sort();
    assert_eq!(listed, ["new.ts", "sub/src/two.ts", "tracked.ts"]);
    assert_eq!(embedded, ["sub/"]);
    fs::remove_dir_all(&root).unwrap();
}
