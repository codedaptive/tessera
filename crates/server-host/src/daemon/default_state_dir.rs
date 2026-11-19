//! The machine state dir when `CODEGRAPH_STATE_DIR` is not set.

use std::path::{Path, PathBuf};

/// `<xdg_state_home>/tessera` when `XDG_STATE_HOME` is set, non-empty and absolute (the XDG base directory
/// spec ignores a relative value); otherwise `<home>/.local/state/tessera`, the spec's default for it. Pure: the
/// path is joined as given, never canonicalized.
pub fn default_state_dir(xdg_state_home: Option<&str>, home: &Path) -> PathBuf {
    match xdg_state_home.map(Path::new) {
        Some(xdg) if xdg.is_absolute() => xdg.join("tessera"),
        _ => home.join(".local/state/tessera"),
    }
}
