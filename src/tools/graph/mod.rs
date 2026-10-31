//! The graph algorithms, ported from CodeGraph's `src/graph/` (fork commit f2b04c92).
//!
//! Every algorithm reads the graph through `reader::GraphReader`; `reader::InMemoryGraph` implements it over
//! `crate::shared` nodes and edges for tests, and `store_reader::StoreGraph` over the index database. `traversal`
//! is traversal.ts (callers, callees, impact, paths), `queries` is queries.ts (the graph-level queries), and the
//! rest follow their fork files one to one.

pub mod cobol_copybooks;
pub mod go_package;
pub mod queries;
pub mod reader;
pub mod store_reader;
pub mod symbol_lookup;
pub mod synthesized_hop;
pub mod traversal;
pub mod type_hierarchy;

#[cfg(test)]
mod test_support;
