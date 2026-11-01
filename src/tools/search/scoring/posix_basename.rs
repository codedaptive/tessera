//! `posix_basename`: Node's `path.posix.basename(p)`, for the path scorers.

/// The last `/`-separated segment of `path`, trailing slashes ignored; empty for `/` or an empty path.
pub(super) fn posix_basename(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(i) => &trimmed[i + 1..],
        None => trimmed,
    }
}
