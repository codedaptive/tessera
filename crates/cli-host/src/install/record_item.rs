//! `record_item`: add one placed item to the manifest and save it at once.

use super::{install_manifest::InstallManifest, manifest_item::ManifestItem, save_manifest::save_manifest};

/// Adds `item`, or replaces the item of the same kind and path in place (a re-install), keeping `created_file`
/// when the earlier install created the file. Saved after each item so a run that fails part-way still records
/// what it placed.
pub(super) fn record_item(manifest: &mut InstallManifest, mut item: ManifestItem) -> Result<(), String> {
    match manifest.items.iter_mut().find(|old| old.kind == item.kind && old.path == item.path) {
        Some(old) => {
            item.created_file |= old.created_file;
            *old = item;
        }
        None => manifest.items.push(item),
    }
    save_manifest(manifest)
}
