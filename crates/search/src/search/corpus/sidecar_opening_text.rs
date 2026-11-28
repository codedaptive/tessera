//! `sidecar_opening_text`: the error text for a sidecar file that failed to open.

use std::fmt::Display;
use std::path::Path;

/// The error text when opening the sidecar file at `path` failed with `err`.
pub(super) fn sidecar_opening_text(path: &Path, err: impl Display) -> String {
    format!("search sidecar: opening {}: {err}", path.display())
}
