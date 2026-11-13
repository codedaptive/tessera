//! Tests of `own_file_read`: unit cases.

use std::os::unix::fs::MetadataExt;
use repo_state::git::temp_dir;
use super::OwnFile;

#[test]
fn s124_own_file_reads_identity_and_bytes() {
    let root = temp_dir("own-file-read");
    let path = root.join("file");
    std::fs::write(&path, b"owned\0bytes").unwrap();
    let metadata = std::fs::metadata(&path).unwrap();
    let found = OwnFile::read(&path).unwrap();
    assert_eq!(found.dev, metadata.dev());
    assert_eq!(found.ino, metadata.ino());
    assert_eq!(found.content, b"owned\0bytes");
}

#[test]
fn s124_own_file_missing_is_none() {
    let root = temp_dir("own-file-missing");
    assert_eq!(OwnFile::read(&root.join("missing")), None);
}
