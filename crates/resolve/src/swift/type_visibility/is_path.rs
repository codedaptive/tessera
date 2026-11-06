//! `SwiftTypes::is_path`: does a member's owner path name the type at a path?

use super::swift_types::SwiftTypes;

impl SwiftTypes<'_> {
    /// Whether a member's owner path names the type at `path`, as written or module-qualified (`extension Kit.Tool`)
    /// (fork `isPath`).
    pub(super) fn is_path(&self, owner: &str, path: &str) -> bool {
        owner == path || self.module_qualified(path, owner)
    }
}
