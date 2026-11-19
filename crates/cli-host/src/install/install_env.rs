//! `InstallEnv`: what `install` and `uninstall` read from the process, passed in so tests use a fake home.

use std::path::PathBuf;

/// The process facts install and uninstall act on. `path` is `$PATH` (for the short-name lookup and the PATH note),
/// `xdg_state_home` places the manifest, `current_exe` is the binary being installed, `cwd` is the project for
/// `--location local` and the base for PATH's empty and relative entries, and `interactive` is whether stdin is a
/// terminal: install shows its picker only then; uninstall never asks and does not read it.
pub struct InstallEnv {
    pub home: PathBuf,
    pub path: Option<String>,
    pub xdg_state_home: Option<String>,
    pub current_exe: PathBuf,
    pub cwd: PathBuf,
    pub interactive: bool,
}
