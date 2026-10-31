use std::fs;

use crate::extract::discover::find_ignored_embedded_repos;
use crate::extract::discover::GitignoreRules;
use crate::extract::discover::run_git;

#[test]
fn finds_only_opted_in_repos_under_ignored_folders() {
    let root = std::env::temp_dir().join(format!("tessera-ignored-embedded-{}", std::process::id()));
    for repo in ["repos/a", "repos/b"] {
        fs::create_dir_all(root.join(repo)).unwrap();
        run_git(&root.join(repo), &["init", "-q"]).unwrap();
    }
    fs::write(root.join(".gitignore"), "/repos/\n").unwrap();
    run_git(&root, &["init", "-q"]).unwrap();
    assert!(find_ignored_embedded_repos(&root, None, "").is_empty());
    let child = GitignoreRules::from_lines(&["repos/a/"]);
    assert_eq!(find_ignored_embedded_repos(&root, Some(&child), ""), ["repos/a/"]);
    let parent = GitignoreRules::from_lines(&["repos/"]);
    let mut all = find_ignored_embedded_repos(&root, Some(&parent), "");
    all.sort();
    assert_eq!(all, ["repos/a/", "repos/b/"]);
    fs::remove_dir_all(&root).unwrap();
}
