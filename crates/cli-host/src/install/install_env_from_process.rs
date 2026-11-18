//! `InstallEnv::from_process`: the running process's environment.

use super::install_env::InstallEnv;
use std::io::IsTerminal;
use std::path::PathBuf;

impl InstallEnv {
    /// Reads `HOME` (an error when missing or empty: the placed binary, links and global harness files are under it), `PATH`,
    /// `XDG_STATE_HOME`, the running executable, the current directory, and whether stdin is a terminal.
    pub fn from_process() -> Result<InstallEnv, String> {
        let home = std::env::var("HOME").ok().filter(|home| !home.is_empty()).ok_or("HOME is not set")?;
        Ok(InstallEnv {
            home: PathBuf::from(home),
            path: std::env::var("PATH").ok(),
            xdg_state_home: std::env::var("XDG_STATE_HOME").ok(),
            current_exe: std::env::current_exe().map_err(|e| format!("cannot find the running executable: {e}"))?,
            cwd: std::env::current_dir().map_err(|e| format!("cannot read the current directory: {e}"))?,
            interactive: std::io::stdin().is_terminal(),
        })
    }
}
