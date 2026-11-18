//! `place_link`: make a symlink install owns.

use super::{
    create_dirs::create_dirs, install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem,
    record_item::record_item, recorded_item::recorded_item,
};
use std::io::Write;
use std::path::Path;

/// Makes `link` a symlink to `target` and records it. Anything already at `link` is replaced only when it is a
/// symlink install recorded there; otherwise it is left and the skip is said on `out`.
pub(super) fn place_link(link: &Path, target: &Path, manifest: &mut InstallManifest, out: &mut dyn Write) -> Result<(), String> {
    let existing = std::fs::symlink_metadata(link).ok();
    let ours = recorded_item(manifest, ItemKind::Link, link).is_some();
    if existing.as_ref().is_some_and(|meta| !(ours && meta.file_type().is_symlink())) {
        let _ = writeln!(out, "skipped {}: it exists and was not placed by install", link.display());
        return Ok(());
    }
    let fail = |e: std::io::Error| format!("cannot link {}: {e}", link.display());
    create_dirs(link.parent().unwrap_or(link), manifest)?;
    if existing.is_some() {
        std::fs::remove_file(link).map_err(fail)?;
    }
    std::os::unix::fs::symlink(target, link).map_err(fail)?;
    record_item(manifest, ManifestItem { target: Some(target.to_path_buf()), ..ManifestItem::new(ItemKind::Link, link) })?;
    let _ = writeln!(out, "linked {} -> {}", link.display(), target.display());
    Ok(())
}
