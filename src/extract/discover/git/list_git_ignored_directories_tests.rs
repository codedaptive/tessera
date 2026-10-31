use std::fs;

use crate::extract::discover::list_git_ignored_directories;
use crate::extract::discover::run_git;

#[test]
fn lists_ignored_folders_relative_to_a_subfolder_root_without_the_self_entry() {
    let root = std::env::temp_dir().join(format!("tessera-ignored-dirs-{}", std::process::id()));
    fs::create_dir_all(root.join("app/pkg/build")).unwrap();
    fs::create_dir_all(root.join("child/src")).unwrap();
    fs::write(root.join("app/pkg/build/out.ts"), "x").unwrap();
    // A file git lists keeps `pkg/` from collapsing into one ignored entry.
    fs::write(root.join("app/pkg/app.ts"), "x").unwrap();
    fs::write(root.join("child/src/a.ts"), "x").unwrap();
    fs::write(root.join(".gitignore"), "build/\n/child/\n").unwrap();
    run_git(&root, &["init", "-q"]).unwrap();
    assert_eq!(list_git_ignored_directories(&root.join("app")), ["pkg/build/"]);
    assert!(list_git_ignored_directories(&root.join("child")).is_empty());
    fs::remove_dir_all(&root).unwrap();
}
