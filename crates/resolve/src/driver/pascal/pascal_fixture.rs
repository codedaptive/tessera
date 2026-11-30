//! Fixtures for the Pascal scope tests: Pascal nodes, references and a project of indexed files.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, Node, NodeKind};

/// A Pascal node at `line`, column 0, ten lines long.
pub(super) fn pnode(id: &str, kind: NodeKind, name: &str, qualified_name: &str, file: &str, line: u32) -> Node {
    node(id, kind, name, qualified_name, file, Language::Pascal, line)
}

/// A Pascal `references` reference from node `from` at `line` of `file`.
pub(super) fn pref(from: &str, file: &str, line: u32) -> UnresolvedRef {
    uref(from, "Name", EdgeKind::References.into(), file, Language::Pascal, line)
}

/// A context holding `nodes` and the indexed `files` with their text.
pub(super) fn project(files: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = context_of(nodes);
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    ctx
}

/// The ids of `nodes`, in order.
pub(super) fn ids<'a>(nodes: impl IntoIterator<Item = &'a Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id.clone()).collect()
}
