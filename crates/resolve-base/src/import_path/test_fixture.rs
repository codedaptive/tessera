//! Fixtures for the import path tests.

use serde_json::Value;

use super::build_python_module_index::build_python_module_index;
use super::PythonModuleIndex;
use crate::context::MemoryContext;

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

/// The Python module index of indexed (empty) files plus on-disk build configs that are not indexed.
pub(super) fn python_index(files: &[&str], configs: &[&str]) -> PythonModuleIndex {
    let mut ctx = MemoryContext::default();
    for file in files {
        ctx.add_file(file, "");
    }
    for config in configs {
        ctx.add_disk_file(config, "");
    }
    build_python_module_index(&ctx)
}
