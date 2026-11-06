//! Fixtures for the import path tests.

use serde_json::Value;

use crate::resolve::context::MemoryContext;

/// Indexed source files (empty) plus on-disk files that are not indexed (configs and manifests).
pub(super) fn project(indexed: &[&str], disk: &[(&str, Value)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for path in indexed {
        ctx.add_file(path, "");
    }
    for (path, content) in disk {
        ctx.add_disk_file(path, &content.to_string());
    }
    ctx
}
