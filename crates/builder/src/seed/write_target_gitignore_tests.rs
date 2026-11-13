//! Tests of `write_target_gitignore`: unit cases.

use repo_state::git::temp_dir;
use super::write_target_gitignore::write_target_gitignore;

#[test]
fn s124_gitignore_copies_source_bytes() {
    let root = temp_dir("gitignore-source");
    let source = root.join("source");
    let target = root.join("target");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&target).unwrap();
    std::fs::write(source.join(".gitignore"), b"custom\0\xff\n").unwrap();
    assert!(write_target_gitignore(&source, &target).unwrap().is_some());
    assert_eq!(std::fs::read(target.join(".gitignore")).unwrap(), b"custom\0\xff\n");
}

#[test]
fn s124_gitignore_uses_standard_text_when_source_missing() {
    let root = temp_dir("gitignore-default");
    assert!(write_target_gitignore(&root.join("missing"), &root).unwrap().is_some());
    assert_eq!(std::fs::read(root.join(".gitignore")).unwrap(), "# CodeGraph data files — local to each machine, not for committing.\n# Ignore everything in .codegraph/ except this file itself, so transient\n# files (the database, daemon.pid, sockets, logs) never show up in git.\n*\n!.gitignore\n".as_bytes());
}

#[test]
fn s124_gitignore_keeps_existing_bytes() {
    let root = temp_dir("gitignore-existing");
    std::fs::write(root.join(".gitignore"), b"user\0\xff").unwrap();
    assert!(write_target_gitignore(&root.join("missing"), &root).unwrap().is_none());
    assert_eq!(std::fs::read(root.join(".gitignore")).unwrap(), b"user\0\xff");
}
