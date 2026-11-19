use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::watched_ref::watched_ref;

const COMMON: &str = "/repo/common";
const BRANCH: &str = "refs/heads/wo/server/x";

#[test]
fn zut_watched_ref_returns_existing_loose_ref() {
    let existing = HashSet::from([
        Path::new("/repo/common/refs"),
        Path::new("/repo/common/refs/heads"),
        Path::new("/repo/common/refs/heads/wo"),
        Path::new("/repo/common/refs/heads/wo/server"),
        Path::new("/repo/common/refs/heads/wo/server/x"),
    ]);
    assert_eq!(
        watched_ref(Path::new(COMMON), BRANCH, &|path| existing.contains(path)),
        Some(PathBuf::from("/repo/common/refs/heads/wo/server/x")),
    );
}

#[test]
fn zut_watched_ref_returns_nearest_existing_nested_directory() {
    let existing = HashSet::from([
        Path::new("/repo/common/refs"),
        Path::new("/repo/common/refs/heads"),
        Path::new("/repo/common/refs/heads/wo"),
        Path::new("/repo/common/refs/heads/wo/server"),
    ]);
    assert_eq!(
        watched_ref(Path::new(COMMON), BRANCH, &|path| existing.contains(path)),
        Some(PathBuf::from("/repo/common/refs/heads/wo/server")),
    );
}

#[test]
fn zut_watched_ref_returns_heads_when_deeper_directories_are_missing() {
    let existing = HashSet::from([
        Path::new("/repo/common/refs"),
        Path::new("/repo/common/refs/heads"),
    ]);
    assert_eq!(
        watched_ref(Path::new(COMMON), BRANCH, &|path| existing.contains(path)),
        Some(PathBuf::from("/repo/common/refs/heads")),
    );
}

#[test]
fn zut_watched_ref_returns_refs_when_no_deeper_directory_exists() {
    let existing = HashSet::from([Path::new("/repo/common/refs")]);
    assert_eq!(
        watched_ref(Path::new(COMMON), BRANCH, &|path| existing.contains(path)),
        Some(PathBuf::from("/repo/common/refs")),
    );
}

#[test]
fn zut_watched_ref_returns_none_when_refs_does_not_exist() {
    let existing = HashSet::from([Path::new("/repo/common")]);
    assert_eq!(
        watched_ref(Path::new(COMMON), BRANCH, &|path| existing.contains(path)),
        None,
    );
}

#[test]
fn zut_watched_ref_rejects_head_without_refs_prefix() {
    let existing = HashSet::from([
        Path::new("/repo/common/HEAD"),
        Path::new("/repo/common/refs"),
    ]);
    assert_eq!(
        watched_ref(Path::new(COMMON), "HEAD", &|path| existing.contains(path)),
        None,
    );
}

#[test]
fn zut_watched_ref_rejects_parent_relative_branch() {
    let existing = HashSet::from([
        Path::new("/repo/common"),
        Path::new("/repo/common/refs"),
        Path::new("/repo/common/../x"),
    ]);
    assert_eq!(
        watched_ref(Path::new(COMMON), "../x", &|path| existing.contains(path)),
        None,
    );
}

#[test]
fn zut_watched_ref_rejects_parent_component_after_refs() {
    let existing = HashSet::from([
        Path::new("/repo/common/refs"),
        Path::new("/repo/common/refs/../objects"),
    ]);
    assert_eq!(
        watched_ref(Path::new(COMMON), "refs/../objects", &|path| existing.contains(path)),
        None,
    );
}
