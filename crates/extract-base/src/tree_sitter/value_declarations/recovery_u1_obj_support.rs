//! Test-only readers for the recovery U1 object-owner tests: the symbol that contains a node, the function-as-value
//! references a scope records, the in-file value reads a reader resolves, and a node's qualified name.

use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// The kind and name of the node whose `contains` edge reaches the first node named `name`.
pub fn container_of(result: &ExtractionResult, name: &str) -> Option<(NodeKind, String)> {
    let id = &result.nodes.iter().find(|n| n.name == name)?.id;
    let edge = result
        .edges
        .iter()
        .find(|e| e.kind == EdgeKind::Contains && e.target == *id)?;
    result
        .nodes
        .iter()
        .find(|n| n.id == edge.source)
        .map(|n| (n.kind, n.name.clone()))
}

/// The `function_ref` names recorded from the nodes named `owner`, sorted, duplicates kept.
pub fn fn_refs_from<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == owner)
        .map(|n| n.id.as_str())
        .collect();
    let mut names: Vec<&str> = result
        .unresolved_references
        .iter()
        .filter(|r| ids.contains(&r.from_node_id.as_str()) && r.reference_kind == ReferenceKind::FunctionRef)
        .map(|r| r.reference_name.as_str())
        .collect();
    names.sort();
    names
}

/// The names of the targets of the in-file `references` edges from the nodes named `reader`, sorted.
pub fn value_reads<'a>(result: &'a ExtractionResult, reader: &str) -> Vec<&'a str> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == reader)
        .map(|n| n.id.as_str())
        .collect();
    let mut names: Vec<&str> = result
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::References && ids.contains(&e.source.as_str()))
        .filter_map(|e| result.nodes.iter().find(|n| n.id == e.target))
        .map(|n| n.name.as_str())
        .collect();
    names.sort();
    names
}

/// The qualified name of the first node named `name`.
pub fn qualified<'a>(result: &'a ExtractionResult, name: &str) -> Option<&'a str> {
    result
        .nodes
        .iter()
        .find(|n| n.name == name)
        .map(|n| n.qualified_name.as_str())
}
