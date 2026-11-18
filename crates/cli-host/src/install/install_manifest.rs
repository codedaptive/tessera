//! `InstallManifest`: the record of what install placed, which uninstall removes.

use super::manifest_item::ManifestItem;
use std::path::PathBuf;

/// The items install placed, in the order it placed them, and the file they are saved in
/// (`<state dir>/install.json`).
pub(super) struct InstallManifest {
    pub path: PathBuf,
    pub items: Vec<ManifestItem>,
}
