//! `place_binary`: copy the running binary to `~/.local/bin/tessera`.

use super::{
    create_dirs::create_dirs, install_env::InstallEnv, install_manifest::InstallManifest, item_kind::ItemKind,
    manifest_item::ManifestItem, package_manager_prefix::package_manager_prefix, record_item::record_item,
    recorded_item::recorded_item,
};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Places the binary unless `no_place`, the binary is under a package manager prefix, or the target exists and
/// install did not place it; each skip is said on `out`. The file name is the unattended name: the MCP config runs
/// it later (S-171 item 3). The copy goes to a temporary file beside the target and is renamed over it, so a
/// running copy of the old binary keeps its file. Returns the placed path, None when skipped.
pub(super) fn place_binary(
    env: &InstallEnv,
    no_place: bool,
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> Result<Option<PathBuf>, String> {
    let exe = env.current_exe.display();
    let target = env.home.join(".local/bin").join(shared::UNATTENDED_PROGRAM_NAME);
    if no_place {
        let _ = writeln!(out, "skipped placing the binary (--no-place); using {exe}");
        return Ok(None);
    }
    if let Some(prefix) = package_manager_prefix(&env.current_exe) {
        let _ = writeln!(out, "skipped placing the binary: {exe} is under the package manager prefix {prefix}; using it there");
        return Ok(None);
    }
    if std::fs::symlink_metadata(&target).is_ok() && recorded_item(manifest, ItemKind::Binary, &target).is_none() {
        let _ = writeln!(out, "skipped placing the binary: {} exists and was not placed by install; using {exe}", target.display());
        return Ok(None);
    }
    if same_file(&env.current_exe, &target) {
        let _ = writeln!(out, "kept {}: it is the running binary", target.display());
    } else {
        copy_over(&env.current_exe, &target, manifest)?;
        let _ = writeln!(out, "placed {}", target.display());
    }
    record_item(manifest, ManifestItem::new(ItemKind::Binary, &target))?;
    Ok(Some(target))
}

fn same_file(a: &Path, b: &Path) -> bool {
    matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}

fn copy_over(source: &Path, target: &Path, manifest: &mut InstallManifest) -> Result<(), String> {
    let dir = target.parent().unwrap_or(target);
    create_dirs(dir, manifest)?;
    let temp = dir.join(format!(".{}.install-{}", shared::UNATTENDED_PROGRAM_NAME, std::process::id()));
    let fail = |e: std::io::Error| format!("cannot place {}: {e}", target.display());
    let copied = std::fs::copy(source, &temp)
        .and_then(|_| std::fs::set_permissions(&temp, std::fs::Permissions::from_mode(0o755)))
        .and_then(|_| std::fs::rename(&temp, target));
    if copied.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    copied.map_err(fail)
}
