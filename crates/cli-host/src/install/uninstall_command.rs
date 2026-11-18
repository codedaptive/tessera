//! `tessera uninstall`: remove what `tessera install` placed, as its manifest records it.

use super::{
    install_env::InstallEnv, item_kind::ItemKind, load_manifest::load_manifest, manifest_item::ManifestItem,
    parse_uninstall_args::parse_uninstall_args, remove_item::remove_item,
};
use std::io::{BufRead, Write};

/// Removes the manifest's items in the order MCP entries, skills, links, binary, then the directories install
/// created (deepest first, once empty), then the manifest itself. Each item goes only while it is still what install
/// placed; otherwise it is left and said on `out`. Without a manifest it says there is nothing to uninstall and
/// touches nothing. The manifest is read from `install.json` in `default_state_dir` (`CODEGRAPH_STATE_DIR` is not
/// read). On a terminal without `-y` it asks first. Returns 1 for an argument error, an unreadable manifest, or when
/// a removal failed (each `error: ` on `err`; the rest still run); else 0.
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
    let mut failed = false;
    for item in removal_order(&manifest.items) {
        if let Err(message) = remove_item(item, out) {
            let _ = writeln!(err, "error: {message}");
            failed = true;
        }
    }
    match std::fs::remove_file(&path) {
        Ok(()) => {
            let _ = writeln!(out, "removed {}", path.display());
        }
        Err(e) => {
            let _ = writeln!(err, "error: cannot remove {}: {e}", path.display());
            failed = true;
        }
    }
    i32::from(failed)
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
