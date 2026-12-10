//! Tests of `write_target_gitignore`: unit cases.

use repo_state::git::temp_dir;
use super::write_target_gitignore::write_target_gitignore;

#[test]
fn s124_gitignore_writes_the_standard_text() {
    let root = temp_dir("gitignore-default");
    assert!(write_target_gitignore(&root).unwrap().is_some());
    // Store's standard text, as store writes it into a fresh data folder.
    let scratch = temp_dir("gitignore-store-standard");
    ::store::location::create_directory_in(&scratch, None).unwrap();
    let standard = std::fs::read(scratch.join(::store::location::DEFAULT_CODEGRAPH_DIR).join(".gitignore")).unwrap();
    assert_eq!(std::fs::read(root.join(".gitignore")).unwrap(), standard);
}

#[test]
fn s124_gitignore_keeps_existing_bytes() {
    let root = temp_dir("gitignore-existing");
    std::fs::write(root.join(".gitignore"), b"user\0\xff").unwrap();
    assert!(write_target_gitignore(&root).unwrap().is_none());
    assert_eq!(std::fs::read(root.join(".gitignore")).unwrap(), b"user\0\xff");
}
