//! `remove_item`: remove one placed item if it is still what install placed.

use super::{item_kind::ItemKind, manifest_item::ManifestItem, remove_mcp_entry::remove_mcp_entry};
use std::io::Write;

/// An MCP entry goes through `remove_mcp_entry`; a skill or binary is removed while it is a file; a link while it
/// still points at its recorded target; a directory once it is empty. Anything else is left and said on `out`.
pub(super) fn remove_item(item: &ManifestItem, out: &mut dyn Write) -> Result<(), String> {
    let path = &item.path;
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        let _ = writeln!(out, "skipped {}: it is gone", path.display());
        return Ok(());
    };
    let fail = |e: std::io::Error| format!("cannot remove {}: {e}", path.display());
    let ours = match item.kind {
        ItemKind::Mcp => return remove_mcp_entry(item, out),
        ItemKind::Skill | ItemKind::Binary => meta.is_file(),
        ItemKind::Link => meta.file_type().is_symlink() && std::fs::read_link(path).ok() == item.target,
        ItemKind::Dir => meta.is_dir(),
    };
    if !ours {
        let _ = writeln!(out, "skipped {}: changed since install", path.display());
        return Ok(());
    }
    if item.kind == ItemKind::Dir {
        if std::fs::read_dir(path).map_err(fail)?.next().is_some() {
            let _ = writeln!(out, "left {}: not empty", path.display());
            return Ok(());
        }
        std::fs::remove_dir(path).map_err(fail)?;
    } else {
        std::fs::remove_file(path).map_err(fail)?;
    }
    let _ = writeln!(out, "removed {}", path.display());
    Ok(())
}
