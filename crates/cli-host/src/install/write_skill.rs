//! `write_skill`: write Tessera's skill file for one harness.

use super::{
    content_digest::content_digest, create_dirs::create_dirs, file_has_digest::file_has_digest, harness::Harness, install_manifest::InstallManifest,
    item_kind::ItemKind, manifest_item::ManifestItem, record_item::record_item, recorded_item::recorded_item,
};
use std::io::Write;
use std::path::Path;

/// Writes the skill (`skill.md`, shipped inside the binary so it matches the installed version, with `{program}`
/// as the name a person types, S-171 item 2) to `path` and records it with its digest. Anything already at `path`,
/// a dangling symlink included, is replaced only when install recorded it as a skill and it is still a regular file
/// with the recorded digest; otherwise it is left, never written through, and the skip is said on `out` (S-193.2).
pub(super) fn write_skill(path: &Path, harness: Harness, manifest: &mut InstallManifest, out: &mut dyn Write) -> Result<(), String> {
    if std::fs::symlink_metadata(path).is_ok() && !is_unchanged_skill(path, manifest) {
        let why = match recorded_item(manifest, ItemKind::Skill, path) {
            Some(_) => "changed since install",
            None => "exists and was not written by install",
        };
        let _ = writeln!(out, "skipped the {} skill: {} {why}", harness.id(), path.display());
        return Ok(());
    }
    create_dirs(path.parent().unwrap_or(path), manifest)?;
    let text = include_str!("skill.md").replace("{program}", shared::PROGRAM_NAME);
    std::fs::write(path, &text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let digest = content_digest(&mut text.as_bytes()).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    record_item(manifest, ManifestItem { harness: Some(harness), digest: Some(digest), ..ManifestItem::new(ItemKind::Skill, path) })?;
    let _ = writeln!(out, "wrote {}", path.display());
    Ok(())
}

/// True when `path` is a regular file (not a symlink) whose digest is the one recorded for the skill there; a file
/// that cannot be read counts as changed.
fn is_unchanged_skill(path: &Path, manifest: &InstallManifest) -> bool {
    let recorded = recorded_item(manifest, ItemKind::Skill, path).and_then(|item| item.digest.as_deref());
    file_has_digest(path, recorded).unwrap_or(false)
}
