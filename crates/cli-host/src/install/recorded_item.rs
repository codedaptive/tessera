//! `recorded_item`: the manifest's item of one kind at one path.

use super::{install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem};
use std::path::Path;

/// The item install recorded for `path` as `kind`, if any: what tells "ours, may be replaced" from "not ours".
pub(super) fn recorded_item<'a>(manifest: &'a InstallManifest, kind: ItemKind, path: &Path) -> Option<&'a ManifestItem> {
    manifest.items.iter().find(|item| item.kind == kind && item.path == path)
}
