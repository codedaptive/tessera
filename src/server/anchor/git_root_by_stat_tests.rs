use super::git_root_by_stat::git_root_by_stat;
use crate::shared::test_repo::TempDir;

#[test]
fn finds_the_nearest_git_directory_or_file_and_keeps_a_missing_tail() {
    let tmp = TempDir::new("git-stat-roots");
    assert_eq!(git_root_by_stat(&tmp.join("missing/tail")), None);
    let outer = tmp.join("outer");
    let inner = outer.join("inner");
    std::fs::create_dir_all(outer.join(".git")).unwrap();
    assert_eq!(git_root_by_stat(&inner.join("missing")), Some(outer.clone()));
    std::fs::create_dir_all(&inner).unwrap();
    std::fs::write(inner.join(".git"), b"gitdir: elsewhere").unwrap();
    assert_eq!(git_root_by_stat(&inner.join("missing")), Some(inner));
}

#[cfg(unix)]
#[test]
fn resolves_a_symlink_before_walking_a_missing_tail() {
    let tmp = TempDir::new("git-stat-symlink");
    let root = tmp.join("real");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    let alias = tmp.join("alias");
    std::os::unix::fs::symlink(root.join("src"), &alias).unwrap();
    assert_eq!(git_root_by_stat(&alias.join("new/tail")), Some(root));
}
