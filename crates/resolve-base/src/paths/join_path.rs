//! `join_path`: a directory and a relative path, normalized.

use super::normalize_path::normalize_path;

/// `dir` joined with `rel` and normalized (`path.join` over project-relative paths). `rel` must be relative: a caller
/// that can be handed an absolute path (an `extends` or `file:` value) rejects it first.
pub fn join_path(dir: &str, rel: &str) -> String {
    normalize_path(&format!("{dir}/{rel}"))
}
