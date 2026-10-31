use std::fs;

use crate::extract::discover::git_visible_files;
use crate::extract::discover::run_git;
use crate::extract::discover::ScanConfig;

#[test]
fn applies_the_defaults_to_tracked_files_and_steps_aside_for_an_ignored_root() {
    let root = std::env::temp_dir().join(format!("tessera-visible-{}", std::process::id()));
    for rel in ["app.ts", "dist/out.ts", "child/src/a.ts"] {
        fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
        fs::write(root.join(rel), "x").unwrap();
    }
    fs::write(root.join(".gitignore"), "/child/\n").unwrap();
    run_git(&root, &["init", "-q"]).unwrap();
    run_git(&root, &["add", "-f", "app.ts", "dist/out.ts"]).unwrap();
    let mut files = git_visible_files(&root, &ScanConfig::default()).unwrap();
    files.sort();
    assert_eq!(files, [".gitignore", "app.ts"]);
    assert!(git_visible_files(&root.join("child"), &ScanConfig::default()).is_none());
    fs::remove_dir_all(&root).unwrap();
}
