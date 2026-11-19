//! `package_manager_prefix`: the package manager prefix a binary lives under, if any.

use std::path::Path;

/// Homebrew's prefixes on Apple silicon and Intel. A binary a package manager placed is used where it is (spec item 3).
const PREFIXES: [&str; 2] = ["/opt/homebrew", "/usr/local"];

/// The prefix `exe` is under, compared by whole path components (so `/usr/localx` is not under `/usr/local`).
pub fn package_manager_prefix(exe: &Path) -> Option<&'static str> {
    PREFIXES.into_iter().find(|prefix| exe.starts_with(prefix))
}
