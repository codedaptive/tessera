//! `longest_name`: the longest package name an import path starts with.

/// The longest name that is `import_path` or a prefix of it ending at a `/`, so `@scope/ui/core` prefers a
/// `@scope/ui/core` package over a `@scope/ui` one when both exist.
pub(super) fn longest_name<'a>(
    import_path: &str,
    names: impl Iterator<Item = &'a String>,
) -> Option<&'a String> {
    names
        .filter(|name| {
            import_path == name.as_str()
                || import_path
                    .strip_prefix(name.as_str())
                    .is_some_and(|r| r.starts_with('/'))
        })
        .max_by_key(|name| name.len())
}
