//! `wire_toml_mcp`: add the `codegraph` MCP entry to Codex's `config.toml`.

use super::{
    create_dirs::create_dirs, harness::Harness, install_manifest::InstallManifest, item_kind::ItemKind,
    manifest_item::ManifestItem, record_item::record_item, recorded_item::recorded_item,
    toml_mcp_entry::{add_toml_mcp_entry, has_toml_codegraph_entry, remove_toml_mcp_entry},
};
use std::io::Write;
use std::path::Path;

/// Appends the `[mcp_servers.codegraph]` block running `command` to `path`, leaving every other line as it is. A
/// `path` that exists as anything, a dangling symlink included, is read first, and a read error is returned, so a
/// link is never written through to a missing target. An entry already there in any form `has_toml_codegraph_entry`
/// reads is replaced only when install recorded it and `remove_toml_mcp_entry` finds its table with the recorded
/// command line; otherwise the file is left byte for byte and the skip is said on `out` (S-193.2).
pub(super) fn wire_toml_mcp(
    harness: Harness,
    path: &Path,
    command: &str,
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> Result<(), String> {
    let existed = std::fs::symlink_metadata(path).is_ok();
    let mut text = if existed {
        std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?
    } else {
        String::new()
    };
    if has_toml_codegraph_entry(&text) {
        let recorded = recorded_item(manifest, ItemKind::Mcp, path).and_then(|item| item.command.as_deref());
        match recorded.and_then(|old| remove_toml_mcp_entry(&text, old)) {
            Some(rest) => text = rest,
            None => {
                let _ = writeln!(out, "skipped MCP for {}: {} has a codegraph entry install did not write", harness.id(), path.display());
                return Ok(());
            }
        }
    }
    create_dirs(path.parent().unwrap_or(path), manifest)?;
    std::fs::write(path, add_toml_mcp_entry(&text, command)).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let item = ManifestItem {
        harness: Some(harness),
        command: Some(command.to_owned()),
        created_file: !existed,
        ..ManifestItem::new(ItemKind::Mcp, path)
    };
    record_item(manifest, item)?;
    let _ = writeln!(out, "wired codegraph into {}", path.display());
    Ok(())
}
