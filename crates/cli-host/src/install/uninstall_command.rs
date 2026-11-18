//! `tessera uninstall`: remove what `tessera install` placed, as its manifest records it.

use super::{
    install_env::InstallEnv, install_manifest::InstallManifest, item_kind::ItemKind, load_manifest::load_manifest,
    manifest_item::ManifestItem, parse_uninstall_args::parse_uninstall_args, remove_item::remove_item,
    save_manifest::save_manifest,
};
use std::io::{BufRead, Write};

/// Removes the manifest's items in the order MCP entries, skills, links, binary, then the directories install
/// created (deepest first, once empty). Each item goes only while it is still what install placed; otherwise it is
/// left, said on `out`, and dropped from the record, since it is no longer install's. An item whose removal failed
/// stays recorded, with the recorded directories that still exist: the manifest is written back with those, so a later
/// uninstall retries them, and is deleted only when none remain. Without a manifest it says there is nothing to uninstall and touches nothing. The
/// manifest is read from `install.json` in `default_state_dir` (`CODEGRAPH_STATE_DIR` is not read). On a terminal
/// without `-y` it asks first. Returns 1 for an argument error, an unreadable manifest, or when a removal failed
/// (each `error: ` on `err`; the rest still run); else 0.
pub fn uninstall_command(
    args: &[String],
    env: &InstallEnv,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let program = shared::PROGRAM_NAME;
    let opts = match parse_uninstall_args(args) {
        Ok(opts) => opts,
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 1;
        }
    };
    if opts.help {
        let _ = write!(
            out,
            "Usage: {program} uninstall [options]\n\n\
             Removes what `{program} install` placed and still finds as it placed it.\n\n\
             Options:\n\
             \x20 -y, --yes    do not ask before removing\n\
             \x20 -h, --help   show this help\n"
        );
        return 0;
    }
    let path = ::server_host::daemon::default_state_dir(env.xdg_state_home.as_deref(), &env.home).join("install.json");
    let manifest = match load_manifest(&path) {
        Ok(Some(manifest)) => manifest,
        Ok(None) => {
            let _ = writeln!(out, "Nothing to uninstall: no install manifest at {}", path.display());
            return 0;
        }
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 1;
        }
    };
    if env.interactive && !opts.yes && !confirm(manifest.items.len(), input, out) {
        let _ = writeln!(out, "Nothing removed.");
        return 0;
    }
    let mut failed = Vec::new();
    for item in removal_order(&manifest.items) {
        if let Err(message) = remove_item(item, out) {
            let _ = writeln!(err, "error: {message}");
            failed.push(item.clone());
        }
    }
    // The failed items' directories are still in use, so they stay recorded for the uninstall that retries them.
    if !failed.is_empty() {
        let dirs: Vec<ManifestItem> = manifest.items.iter()
            .filter(|item| item.kind == ItemKind::Dir && item.path.exists() && !failed.contains(item))
            .cloned().collect();
        failed.extend(dirs);
    }
    let kept = InstallManifest { path: manifest.path, items: failed };
    if let Err(message) = finish(&kept, out) {
        let _ = writeln!(err, "error: {message}");
        return 1;
    }
    i32::from(!kept.items.is_empty())
}

/// Writes back the manifest of the items still recorded, or deletes it when there are none.
fn finish(kept: &InstallManifest, out: &mut dyn Write) -> Result<(), String> {
    let path = &kept.path;
    if kept.items.is_empty() {
        std::fs::remove_file(path).map_err(|e| format!("cannot remove {}: {e}", path.display()))?;
        let _ = writeln!(out, "removed {}", path.display());
    } else {
        save_manifest(kept)?;
        let _ = writeln!(out, "kept {} with the {} items not removed", path.display(), kept.items.len());
    }
    Ok(())
}

fn confirm(count: usize, input: &mut dyn BufRead, out: &mut dyn Write) -> bool {
    let _ = write!(out, "Remove {count} items placed by {} install? [y/N] ", shared::PROGRAM_NAME);
    let _ = out.flush();
    let mut line = String::new();
    let _ = input.read_line(&mut line);
    matches!(line.trim().to_lowercase().as_str(), "y" | "yes")
}

/// MCP entries, skills, links, the binary, then directories with the deepest first, so each is empty when reached.
fn removal_order(items: &[ManifestItem]) -> Vec<&ManifestItem> {
    let mut ordered: Vec<&ManifestItem> = Vec::new();
    for kind in [ItemKind::Mcp, ItemKind::Skill, ItemKind::Link, ItemKind::Binary] {
        ordered.extend(items.iter().filter(|item| item.kind == kind));
    }
    let mut dirs: Vec<&ManifestItem> = items.iter().filter(|item| item.kind == ItemKind::Dir).collect();
    dirs.sort_by_key(|item| std::cmp::Reverse(item.path.components().count()));
    ordered.extend(dirs);
    ordered
}
