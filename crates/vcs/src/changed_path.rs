//! `ChangedPath`: one path that differs between two revisions.

use super::ChangeKind;

/// A path relative to the working copy's root, and how it changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedPath {
    pub path: String,
    pub kind: ChangeKind,
}
