//! An extraction's references as rows to compare with the fork's (`kind:qualifiedName name refKind line:column`, as
//! the fork dist's `extractFromSource` gives them), in any order.

use ::shared::ExtractionResult;
use std::collections::HashMap;

/// Each reference as `from name kind line:column`, its source node written `kind:qualified_name`, sorted.
pub(super) fn reference_rows(result: &ExtractionResult) -> Vec<String> {
    let names: HashMap<&str, String> =
        result.nodes.iter().map(|n| (n.id.as_str(), format!("{}:{}", n.kind.as_str(), n.qualified_name))).collect();
    let mut rows: Vec<String> = result
        .unresolved_references
        .iter()
        .map(|r| {
            let from = names.get(r.from_node_id.as_str()).map_or("?", String::as_str);
            format!("{from} {} {} {}:{}", r.reference_name, r.reference_kind.as_str(), r.line, r.column)
        })
        .collect();
    rows.sort();
    rows
}

/// `expected` sorted, to compare with `reference_rows`.
pub(super) fn sorted(expected: &[&str]) -> Vec<String> {
    let mut rows: Vec<String> = expected.iter().map(|row| row.to_string()).collect();
    rows.sort();
    rows
}
