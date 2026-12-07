//! The CLI's JSON projections of nodes and edges, shared by the `codegraph_callers` and `codegraph_impact` answers
//! and public for the CLI commands that print the same shapes: `cli_node` (the compact node), `definition_node`
//! (a definition as the CLI heads it) and `edge_with_provenance` (an edge's own fields with its `provenance`).

mod cli_node;
#[cfg(test)]
mod cli_node_tests;
mod definition_node;
#[cfg(test)]
mod definition_node_tests;
mod edge_with_provenance;
#[cfg(test)]
mod edge_with_provenance_tests;

pub use cli_node::cli_node;
pub use definition_node::definition_node;
pub use edge_with_provenance::edge_with_provenance;
