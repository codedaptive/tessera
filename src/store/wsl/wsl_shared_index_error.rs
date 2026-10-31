//! `WslSharedIndexError`: an I/O failure on an index that Windows CodeGraph most likely shares with WSL (the fork's
//! `WslSharedIndexError` in `src/db/wsl-shared-index.ts`).

use std::fmt;
use std::path::PathBuf;

use crate::store::location::{DEFAULT_CODEGRAPH_DIR, WSL_CODEGRAPH_DIR};

/// A SQLite I/O error on the default-named index of a project on a Windows drive under WSL. Across the 9p/DrvFs
/// bridge SQLite's file locking and its `-shm` shared memory do not hold between the two systems, so WSL's
/// connection fails with a bare "disk I/O error" (issue #995). The message tells the user to give WSL its own
/// index. It keeps SQLite's message and extended code, so a caller that branches on them sees the same values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WslSharedIndexError {
    /// SQLite's message, such as "disk I/O error".
    pub reason: String,
    /// SQLite's extended result code, when SQLite reported one.
    pub extended_code: Option<i32>,
    /// The index's data directory (the folder holding `codegraph.db`).
    pub data_dir: PathBuf,
}

impl fmt::Display for WslSharedIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} on the CodeGraph index at {}\n\
             This project is on a Windows drive, where SQLite's file locking doesn't work across the Windows/WSL \
             boundary, so this usually means CodeGraph on Windows is using the same index. Windows and WSL can't \
             share one index on a Windows drive; give WSL its own:\n  \
             1. Set CODEGRAPH_DIR={WSL_CODEGRAPH_DIR} in the WSL environment (your shell profile, or the env of the \
             MCP server your agent starts).\n  \
             2. Run \"codegraph init\" in WSL to build that index. Windows keeps using {DEFAULT_CODEGRAPH_DIR}.",
            self.reason,
            self.data_dir.display(),
        )
    }
}

impl std::error::Error for WslSharedIndexError {}
