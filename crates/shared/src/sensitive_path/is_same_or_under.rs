//! String containment with a directory boundary.

/// Fork src/utils.ts:93-96 preserves a root's trailing separator and excludes sibling prefixes.
pub(super) fn is_same_or_under(child: &str, parent: &str) -> bool {
    child == parent
        || child.starts_with(&if parent.ends_with('/') {
            parent.to_owned()
        } else {
            format!("{parent}/")
        })
}
