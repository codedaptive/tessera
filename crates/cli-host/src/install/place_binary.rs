//! `place_binary`: copy the running binary to `~/.local/bin/tessera`.

use super::{
    content_digest::content_digest, create_dirs::create_dirs, file_has_digest::file_has_digest, install_env::InstallEnv,
    install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem,
    package_manager_prefix::package_manager_prefix, record_item::record_item, recorded_item::recorded_item,
};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Places the binary unless `no_place`, the binary is under a package manager prefix, or the target exists and is
/// not the file install placed there (not recorded, not a regular file, or its digest is no longer the recorded one,
/// a file that cannot be read included); each skip is said on `out`. The file name is the unattended name: the MCP
/// config runs it later (S-171 item 3). The copy goes to a temporary file beside the target and is renamed over it,
/// so a running copy of the old binary keeps its file.
/// The placed file is recorded with its digest, also when it is the running binary and is kept. Returns the placed
/// path, None when skipped.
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
    if std::fs::symlink_metadata(&target).is_ok() {
        let skip = match recorded_item(manifest, ItemKind::Binary, &target).map(|item| item.digest.clone()) {
            None => Some("was not placed by install"),
            Some(recorded) if file_has_digest(&target, recorded.as_deref()).unwrap_or(false) => None,
            Some(_) => Some("changed since install"),
        };
        if let Some(reason) = skip {
            let _ = writeln!(out, "skipped placing the binary: {} exists and {reason}; using {exe}", target.display());
            return Ok(None);
        }
    }
    if same_file(&env.current_exe, &target) {
        let _ = writeln!(out, "kept {}: it is the running binary", target.display());
    } else {
        copy_over(&env.current_exe, &target, manifest)?;
        let _ = writeln!(out, "placed {}", target.display());
    }
    let digest = std::fs::File::open(&target)
        .and_then(|mut file| content_digest(&mut file))
        .map_err(|e| format!("cannot read {}: {e}", target.display()))?;
    record_item(manifest, ManifestItem { digest: Some(digest), ..ManifestItem::new(ItemKind::Binary, &target) })?;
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
