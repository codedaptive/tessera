use std::fs;

use crate::discover::collect_git_files;
use crate::discover::UniquePaths;
use ccvcslib::GitVcs;

mod integration {
    use super::*;

    #[test]
    fn lists_tracked_and_untracked_files_and_recurses_into_an_untracked_clone() {
        let root = std::env::temp_dir().join(format!("tessera-collect-git-{}", std::process::id()));
        fs::create_dir_all(root.join("sub/src")).unwrap();
        fs::write(root.join("tracked.ts"), "x").unwrap();
        fs::write(root.join("new.ts"), "x").unwrap();
        fs::write(root.join("sub/src/two.ts"), "x").unwrap();
        shared::test_repo::git(&root.join("sub"), &["init", "-q"]);
        shared::test_repo::git(&root, &["init", "-q"]);
        shared::test_repo::git(&root, &["add", "tracked.ts"]);
        let (mut files, mut embedded) = (UniquePaths::default(), Vec::new());
        collect_git_files(&GitVcs::default(), &root, "", &mut files, &mut embedded, None, ".codegraph").unwrap();
        let mut listed = files.order.clone();
        listed.sort();
        assert_eq!(listed, ["new.ts", "sub/src/two.ts", "tracked.ts"]);
        assert_eq!(embedded, ["sub/"]);
        fs::remove_dir_all(&root).unwrap();
    }
}
