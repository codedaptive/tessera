//! `append_rust_macro_calls`: a Rust result's macro-body calls, appended as `calls` references.

use ::shared::{EdgeKind, ExtractionResult, Node, NodeKind, ReferenceKind, UnresolvedReference};

use super::read_rust_macro_calls;

/// Appends the calls read from `source`'s macro bodies to `result` as unresolved `calls` references, in the shape
/// the kernel gives its own Rust refs (no file path, language or candidates; index fills the first two). Each comes
/// from the innermost function or method whose span holds it, else from the file node. A result with no file node
/// gets nothing, and so does a source whose reading runs out of stack (`::kernel::stack`). Nodes, edges and existing
/// refs are left as they are.
pub(crate) fn append_rust_macro_calls(result: &mut ExtractionResult, source: &str) {
    let Some(file) = result.nodes.iter().find(|node| node.kind == NodeKind::File) else {
        return;
    };
    let scopes: Vec<&Node> = result
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Function | NodeKind::Method))
        .collect();
    let Ok(calls) = ::kernel::stack::run_guarded(|| Ok(read_rust_macro_calls(source))) else {
        return;
    };
    let appended: Vec<UnresolvedReference> = calls
        .into_iter()
        .map(|call| {
            let at = (call.line, call.column);
            let owner = scopes
                .iter()
                .filter(|node| {
                    (node.start_line, node.start_column) <= at
                        && at <= (node.end_line, node.end_column)
                })
                .max_by_key(|node| (node.start_line, node.start_column))
                .map_or(file, |node| *node);
            UnresolvedReference {
                from_node_id: owner.id.clone(),
                reference_name: call.name,
                reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
                line: call.line,
                column: call.column,
                file_path: None,
                language: None,
                candidates: None,
                row_id: None,
            }
        })
        .collect();
    result.unresolved_references.extend(appended);
}
