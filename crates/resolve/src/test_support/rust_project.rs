//! A Rust project for unit tests: source files through the kernel extractor, manifests on disk only.

use super::swift_project::swift_project;
use crate::resolve::context::MemoryContext;

/// A `MemoryContext` holding `files`: each `.toml` file on disk only (manifests are no indexed files), every other one
/// indexed with the nodes the kernel extracts from it.
pub(crate) fn rust_project(files: &[(&str, &str)]) -> MemoryContext {
    let (manifests, sources): (Vec<_>, Vec<_>) = files.iter().copied().partition(|(p, _)| p.ends_with(".toml"));
    let mut ctx = swift_project(&sources);
    for (path, text) in manifests {
        ctx.add_disk_file(path, text);
    }
    ctx
}
