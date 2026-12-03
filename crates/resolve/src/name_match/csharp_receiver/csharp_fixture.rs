//! Fixtures for the C# receiver step's tests: a C# node with its lines, and a project of files and nodes.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

/// A C# node, its id its qualified name, spanning `start..=end`.
pub(super) fn cs(kind: NodeKind, qn: &str, file: &str, start: u32, end: u32) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(qn, kind, name, qn, file, Language::Csharp, start);
    n.end_line = end;
    n
}

/// A context holding `files` (indexed and on disk) and `nodes`.
pub(super) fn project(files: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}
