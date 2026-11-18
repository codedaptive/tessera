//! `place_link`: make a symlink install owns.

use super::{
    create_dirs::create_dirs, install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem,
    record_item::record_item, recorded_item::recorded_item,
};
use std::io::Write;
use std::path::Path;

/// Makes `link` a symlink to `target` and records it. Anything already at `link` is replaced only when it is a
/// symlink still pointing at the target install recorded for it; otherwise (a file, or a link repointed since) it
/// is left and the skip is said on `out`.
pub(super) fn place_link(link: &Path, target: &Path, manifest: &mut InstallManifest, out: &mut dyn Write) -> Result<(), String> {
    let existing = std::fs::symlink_metadata(link).is_ok();
    if existing && !is_recorded_link(link, manifest) {
        let why = match recorded_item(manifest, ItemKind::Link, link) {
            Some(_) => "changed since install",
            None => "it exists and was not placed by install",
        };
        let _ = writeln!(out, "skipped {}: {why}", link.display());
        return Ok(());
    }
    let fail = |e: std::io::Error| format!("cannot link {}: {e}", link.display());
    create_dirs(link.parent().unwrap_or(link), manifest)?;
    if existing {
        std::fs::remove_file(link).map_err(fail)?;
    }
    std::os::unix::fs::symlink(target, link).map_err(fail)?;
    record_item(manifest, ManifestItem { target: Some(target.to_path_buf()), ..ManifestItem::new(ItemKind::Link, link) })?;
    let _ = writeln!(out, "linked {} -> {}", link.display(), target.display());
    Ok(())
}

/// True when `link` is a symlink whose target is the one recorded for it; `read_link` fails on anything else.
fn is_recorded_link(link: &Path, manifest: &InstallManifest) -> bool {
    let recorded = recorded_item(manifest, ItemKind::Link, link).and_then(|item| item.target.as_deref());
    recorded.is_some() && std::fs::read_link(link).ok().as_deref() == recorded
}
