//! `directory_with_subpath`: a package directory and an import's subpath.

/// Joins a package directory and an import's subpath, collapsing repeated slashes.
pub(super) fn directory_with_subpath(dir: &str, subpath: &str) -> String {
    let mut joined = format!("{dir}{subpath}");
    while joined.contains("//") {
        joined = joined.replace("//", "/");
    }
    joined
}
