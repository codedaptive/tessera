use std::fs;

use crate::extract::discover::scan_directory_walk;
use crate::extract::discover::ScanConfig;

#[test]
fn applies_each_folders_gitignore_to_its_own_subtree() {
    let root = std::env::temp_dir().join(format!("tessera-walk-{}", std::process::id()));
    for rel in ["app/src/keep.ts", "app/src/skip.ts", "other/src/skip.ts", ".git/objects/pack.ts", "dist/x.ts", "README"] {
        fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
        fs::write(root.join(rel), "x").unwrap();
    }
    fs::write(root.join("app/.gitignore"), "src/skip.ts\n").unwrap();
    let mut files = scan_directory_walk(&root, &ScanConfig::default(), None, None);
    files.sort();
    assert_eq!(files, ["app/src/keep.ts", "other/src/skip.ts"]);
    fs::remove_dir_all(&root).unwrap();
}
