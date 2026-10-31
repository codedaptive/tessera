//! `WslSharedIndexError`: the fork's message, line for line.

use std::path::PathBuf;

use super::WslSharedIndexError;

#[test]
fn the_message_is_the_forks() {
    let err = WslSharedIndexError {
        reason: "disk I/O error".to_string(),
        extended_code: Some(3850),
        data_dir: PathBuf::from("/mnt/c/src/app/.codegraph"),
    };
    let expected = "disk I/O error on the CodeGraph index at /mnt/c/src/app/.codegraph\n\
        This project is on a Windows drive, where SQLite's file locking doesn't work across the Windows/WSL \
        boundary, so this usually means CodeGraph on Windows is using the same index. Windows and WSL can't share \
        one index on a Windows drive; give WSL its own:\n  \
        1. Set CODEGRAPH_DIR=.codegraph-wsl in the WSL environment (your shell profile, or the env of the MCP \
        server your agent starts).\n  \
        2. Run \"codegraph init\" in WSL to build that index. Windows keeps using .codegraph.";
    assert_eq!(err.to_string(), expected);
}
