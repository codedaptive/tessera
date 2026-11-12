use std::fs;

use super::classify_git_dir::git_dir_kind_of;
use crate::discover::{classify_git_dir, GitDirKind};
use vcs::{OwnRepository, VcsError};

#[test]
fn classify_git_dir_follows_the_vcs_answer_on_disk() {
    let root = std::env::temp_dir().join(format!("tessera-classify-vcs-{}", std::process::id()));
    for dir in ["clone/.git", "plain", "wt"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::write(root.join("wt/.git"), "gitdir:\n/r/.git/worktrees/wt\n").unwrap();

    let clone = classify_git_dir(&root.join("clone"));
    let plain = classify_git_dir(&root.join("plain"));
    let worktree = classify_git_dir(&root.join("wt"));
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(clone, GitDirKind::Embedded);
    assert_eq!(plain, GitDirKind::None);
    assert_eq!(worktree, GitDirKind::Worktree);
}

#[test]
fn classify_git_dir_maps_no_repository_to_none() {
    assert_eq!(git_dir_kind_of(Ok(OwnRepository::None)), GitDirKind::None);
}

#[test]
fn classify_git_dir_maps_embedded_repository_to_embedded() {
    assert_eq!(git_dir_kind_of(Ok(OwnRepository::Embedded)), GitDirKind::Embedded);
}

#[test]
fn classify_git_dir_maps_other_working_copy_to_worktree() {
    assert_eq!(git_dir_kind_of(Ok(OwnRepository::OtherWorkingCopy)), GitDirKind::Worktree);
}

#[test]
fn classify_git_dir_maps_not_a_working_copy_error_to_none() {
    assert_eq!(git_dir_kind_of(Err(VcsError::NotAWorkingCopy)), GitDirKind::None);
}

#[test]
fn classify_git_dir_maps_unavailable_error_to_none() {
    assert_eq!(git_dir_kind_of(Err(VcsError::Unavailable)), GitDirKind::None);
}

#[test]
fn classify_git_dir_maps_failed_error_to_none() {
    assert_eq!(git_dir_kind_of(Err(VcsError::Failed("failure".into()))), GitDirKind::None);
}
