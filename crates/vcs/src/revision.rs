//! `Revision`: one revision of a working copy's history.

/// An opaque revision id, as the version-control system prints it (for git, a commit's object id).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Revision(pub String);
