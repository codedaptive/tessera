//! `slash_basename`: the fork's `p.slice(Math.max(p.lastIndexOf('/'), p.lastIndexOf('\\')) + 1)`.

/// What follows the last `/` or `\` of `path` (all of it when there is neither).
pub(super) fn slash_basename(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(i) => &path[i + 1..],
        None => path,
    }
}
