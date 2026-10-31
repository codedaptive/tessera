//! `is_codegraph_data_dir`: a folder holding a CodeGraph index, never walked. Public: sync's watcher skips the same
//! folders.

/// The fork's `isCodeGraphDataDir`: `.codegraph`, any `.codegraph-*` sibling (another environment's index, such as
/// WSL's `.codegraph-wsl`), or the name `CODEGRAPH_DIR` sets when it is a plain folder name.
pub fn is_codegraph_data_dir(name: &str) -> bool {
    if name == ".codegraph" || name.starts_with(".codegraph-") {
        return true;
    }
    let Some(configured) = std::env::var_os("CODEGRAPH_DIR") else {
        return false;
    };
    let configured = configured.to_string_lossy();
    let plain = !configured.is_empty()
        && !configured.contains(['/', '\\'])
        && configured != "."
        && configured != "..";
    plain && name == configured
}
