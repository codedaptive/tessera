use std::fs;
use std::path::PathBuf;

use super::{locate_repository, LocatedRepository};
use crate::git::fake_vcs::FakeVcs;
use crate::git::{temp_dir, GitVcs};

#[test]
fn locates_from_the_git_file_else_the_recorded_common_dir() {
    let dir = temp_dir("locate-repository");
    let write = |path: &str, text: &str| {
        let file = dir.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    };
    fs::create_dir_all(dir.join("recorded")).unwrap();
    write("repo/.git/worktrees/wt/commondir", "../..\n");
    write("wt-rel/.git", "gitdir: ../repo/.git/worktrees/wt\n");
    write("repo/.git/worktrees/abs/commondir", &format!("{}\t\n", dir.join("repo/.git").display()));
    write("wt-abs/.git", &format!("gitdir: {}  \r\nsecond line\n", dir.join("repo/.git/worktrees/abs").display()));
    write("bad-prefix/.git", "gitdir:../repo/.git/worktrees/wt\n");
    write("empty-gitdir/.git", "gitdir: \n");
    write("no-commondir/.git", "gitdir: ../repo/.git\n");
    write("repo/.git/worktrees/gone/commondir", "../../../missing\n");
    write("gone-common/.git", "gitdir: ../repo/.git/worktrees/gone\n");
    write("repo/.git/worktrees/file/commondir", "../../../afile\n");
    write("file-common/.git", "gitdir: ../repo/.git/worktrees/file\n");
    write("afile", "");
    fs::create_dir_all(dir.join("plain")).unwrap();

    let from_file = Some(LocatedRepository { common_dir: dir.join("repo/.git"), from_git_file: true });
    let from_record = Some(LocatedRepository { common_dir: dir.join("recorded"), from_git_file: false });
    let recorded = Some(dir.join("recorded"));
    let rows: [(&str, &str, Option<PathBuf>, Option<LocatedRepository>); 13] = [
        ("relative gitdir and commondir", "wt-rel", None, from_file.clone()),
        ("absolute lines, trailing whitespace", "wt-abs", None, from_file.clone()),
        ("git file wins over the record", "wt-rel", recorded.clone(), from_file.clone()),
        ("first line not gitdir", "bad-prefix", recorded.clone(), None),
        ("empty gitdir", "empty-gitdir", recorded.clone(), None),
        ("admin dir without commondir", "no-commondir", recorded.clone(), None),
        ("common dir missing", "gone-common", recorded.clone(), None),
        ("common dir a file", "file-common", recorded.clone(), None),
        ("no .git, recorded dir", "plain", recorded.clone(), from_record.clone()),
        ("no .git, no record", "plain", None, None),
        ("no .git, recorded dir missing", "plain", Some(dir.join("missing")), None),
        ("no .git, recorded path a file", "plain", Some(dir.join("afile")), None),
        (".git a directory, recorded dir", "repo", recorded.clone(), from_record.clone()),
    ];
    for (case, worktree, recorded_common_dir, expected) in rows {
        assert_eq!(
            locate_repository(&GitVcs::default(), &dir.join(worktree), recorded_common_dir.as_deref()),
            expected,
            "{case}"
        );
    }
    assert_eq!(
        locate_repository(&GitVcs::default(), &dir.join("afile/sub"), recorded.as_deref()),
        from_record,
        "a path component is a file: nothing there, so the record",
    );
    assert_eq!(
        locate_repository(&FakeVcs::default(), &dir.join("wt-rel"), recorded.as_deref()),
        None,
        "a vcs that cannot answer: nothing located, not even the record",
    );
}

#[cfg(unix)]
#[test]
fn a_dangling_git_link_locates_nothing() {
    let dir = temp_dir("locate-repository-dangling");
    fs::create_dir_all(dir.join("recorded")).unwrap();
    fs::create_dir_all(dir.join("dangling")).unwrap();
    std::os::unix::fs::symlink(dir.join("nowhere"), dir.join("dangling/.git")).unwrap();
    assert_eq!(locate_repository(&GitVcs::default(), &dir.join("dangling"), Some(dir.join("recorded").as_path())), None);
}
