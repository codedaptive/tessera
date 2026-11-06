use std::fs;

use crate::extract::discover::classify_git_dir;
use crate::extract::discover::GitDirKind;

#[test]
fn tells_clones_submodules_and_worktrees_apart() {
    let root = std::env::temp_dir().join(format!("tessera-classify-{}", std::process::id()));
    for dir in ["clone/.git", "sub", "wt", "subwt", "plain"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::write(root.join("sub/.git"), "gitdir: ../.git/modules/sub\n").unwrap();
    fs::write(root.join("wt/.git"), "gitdir: /r/.git/worktrees/wt\n").unwrap();
    fs::write(root.join("subwt/.git"), "gitdir: C:\\r\\.git\\modules\\common\\worktrees\\f\n").unwrap();
    assert_eq!(classify_git_dir(&root.join("clone")), GitDirKind::Embedded);
    assert_eq!(classify_git_dir(&root.join("sub")), GitDirKind::Embedded);
    assert_eq!(classify_git_dir(&root.join("wt")), GitDirKind::Worktree);
    assert_eq!(classify_git_dir(&root.join("subwt")), GitDirKind::Worktree);
    assert_eq!(classify_git_dir(&root.join("plain")), GitDirKind::None);
    fs::remove_dir_all(&root).unwrap();
}
