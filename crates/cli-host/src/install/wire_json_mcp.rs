//! `wire_json_mcp`: add the `codegraph` MCP entry to a JSON config (Claude's, Cursor's).

use super::{
    create_dirs::create_dirs, harness::Harness, install_manifest::InstallManifest, item_kind::ItemKind,
    json_mcp_entry::{add_json_mcp_entry, has_json_codegraph_entry}, manifest_item::ManifestItem,
    record_item::record_item, recorded_item::recorded_item,
};
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;

/// Sets `mcpServers.codegraph` in `path` to run `command`, keeping every other key in its order, and writes the
/// file back pretty-printed. An entry already there is replaced only when install recorded it with the command it
/// still has; otherwise it is left and the skip is said on `out` (S-193.2). A file that is not a JSON object, or
/// whose `mcpServers` is not one, is an error and is not written; so is anything at `path` that cannot be read, a
/// dangling symlink included, which is never written through. The record says whether install created the file and
/// whether it added the `mcpServers` key, so uninstall can take out exactly what install put in.
pub(super) fn wire_json_mcp(
    harness: Harness,
    path: &Path,
    command: &str,
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> Result<(), String> {
    let existed = std::fs::symlink_metadata(path).is_ok();
    let mut config = if existed { read_config(path)? } else { json!({}) };
    let created_servers = config.get("mcpServers").is_none();
    if has_json_codegraph_entry(&config) {
        let recorded = recorded_item(manifest, ItemKind::Mcp, path).and_then(|item| item.command.as_deref());
        if recorded.is_none() || config["mcpServers"]["codegraph"]["command"].as_str() != recorded {
            let _ = writeln!(out, "skipped MCP for {}: {} has a codegraph entry install did not write", harness.id(), path.display());
            return Ok(());
        }
    }
    add_json_mcp_entry(&mut config, command);
    create_dirs(path.parent().unwrap_or(path), manifest)?;
    let text = serde_json::to_string_pretty(&config).unwrap_or_default() + "\n";
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let item = ManifestItem {
        harness: Some(harness),
        command: Some(command.to_owned()),
        created_file: !existed,
        created_servers,
        ..ManifestItem::new(ItemKind::Mcp, path)
    };
    record_item(manifest, item)?;
    let _ = writeln!(out, "wired codegraph into {}", path.display());
    Ok(())
}

fn read_config(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let config: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let servers_ok = config.get("mcpServers").is_none_or(Value::is_object);
    if !config.is_object() || !servers_ok {
        return Err(format!("{} is not a JSON object with an mcpServers object; left it as it is", path.display()));
    }
    Ok(config)
}
