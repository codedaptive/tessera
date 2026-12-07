//! `project`: a context fixture of files and nodes.

use ::resolve_base::context::MemoryContext;
use ::shared::Node;

/// A context holding `files` (indexed and on disk) and `nodes`.
pub(in crate::name_match::php) fn project(files: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}
