//! Containment compares strings with a separator boundary.

use super::is_same_or_under::is_same_or_under;

#[test]
fn distinguishes_descendants_from_sibling_prefixes() {
    assert!(is_same_or_under("/home/.ssh", "/home/.ssh"));
    assert!(is_same_or_under("/home/.ssh/key", "/home/.ssh"));
    assert!(!is_same_or_under("/home/.ssh-other", "/home/.ssh"));
    assert!(!is_same_or_under("/home/.SSH", "/home/.ssh"));
}

#[test]
fn preserves_an_existing_trailing_separator() {
    assert!(is_same_or_under("/project", "/"));
    assert!(is_same_or_under("/home/.ssh/key", "/home/.ssh/"));
    assert!(!is_same_or_under("/home/.ssh-other/key", "/home/.ssh/"));
}
