//! `write_skill`: write Tessera's skill file for one harness.

use super::{
    create_dirs::create_dirs, harness::Harness, install_manifest::InstallManifest, item_kind::ItemKind,
    manifest_item::ManifestItem, record_item::record_item, recorded_item::recorded_item,
};
use std::io::Write;
use std::path::Path;

/// Writes the skill (`skill.md`, shipped inside the binary so it matches the installed version, with `{program}`
/// as the name a person types, S-171 item 2) to `path` and records it. A file already there that install did not
/// write is left, and the skip is said on `out` (S-193.2).
pub(super) fn write_skill(path: &Path, harness: Harness, manifest: &mut InstallManifest, out: &mut dyn Write) -> Result<(), String> {
    if path.exists() && recorded_item(manifest, ItemKind::Skill, path).is_none() {
        let _ = writeln!(out, "skipped the {} skill: {} exists and was not written by install", harness.id(), path.display());
        return Ok(());
    }
    create_dirs(path.parent().unwrap_or(path), manifest)?;
    let text = include_str!("skill.md").replace("{program}", shared::PROGRAM_NAME);
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    record_item(manifest, ManifestItem { harness: Some(harness), ..ManifestItem::new(ItemKind::Skill, path) })?;
    let _ = writeln!(out, "wrote {}", path.display());
    Ok(())
}
