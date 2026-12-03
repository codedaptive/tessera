//! `symbol_lookup`: the nodes A1's `symbol` argument names, as an id or as a name.

use ::tool_support::file_symbol_nodes;
use ::tool_support::handlers::symbols::{find_all_symbols, SymbolMatches};
use ::tool_support::handlers::xiu::SymbolId;
use ::tool_support::project::IndexedProject;

/// With `id` (the query read as an id by `id_file`, server spec rule 34): the id's file's indexed symbols whose
/// stored qualified name is the id's, as the index holds them (a recorded file gone from disk still gives its
/// nodes), with no note; a file the index has no record for yet gives no nodes. Without it, `query` is a bare or
/// qualified name, looked up as the other symbol tools look one up (`find_all_symbols`), note included.
pub fn symbol_lookup(
    project: &IndexedProject,
    query: &str,
    id: Option<&SymbolId>,
) -> SymbolMatches {
    match id {
        Some(id) => SymbolMatches {
            nodes: file_symbol_nodes(project.graph(), &id.file)
                .into_iter()
                .filter(|node| node.qualified_name == id.qualified_name)
                .collect(),
            note: String::new(),
        },
        None => find_all_symbols(project, query),
    }
}
