use crate::dot_git_entry::DotGitEntry;
use crate::read_dot_git_entry::read_dot_git_entry;
use shared::test_support::TempDir;
use std::fs;

#[test]
fn directory_is_a_folder() {
    let dir = TempDir::new("dot-git-folder");
    fs::create_dir(dir.join(".git")).unwrap();
    assert_eq!(read_dot_git_entry(&dir.path), DotGitEntry::Folder);
}

#[test]
fn utf8_file_is_pointer_with_text_untouched() {
    let dir = TempDir::new("dot-git-pointer");
    fs::write(dir.join(".git"), "  gitdir: ../repo  \nsecond line\n").unwrap();
    assert_eq!(
        read_dot_git_entry(&dir.path),
        DotGitEntry::Pointer("  gitdir: ../repo  \nsecond line\n".into())
    );
}

#[test]
fn non_utf8_file_is_absent() {
    let dir = TempDir::new("dot-git-non-utf8");
    fs::write(dir.join(".git"), b"gitdir: \xff\n").unwrap();
    assert_eq!(read_dot_git_entry(&dir.path), DotGitEntry::Absent);
}

#[test]
fn missing_entry_is_absent() {
    let dir = TempDir::new("dot-git-missing");
    assert_eq!(read_dot_git_entry(&dir.path), DotGitEntry::Absent);
}
