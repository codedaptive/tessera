//! The graph algorithms, ported from CodeGraph's `src/graph/` (fork commit f2b04c92).
//!
//! Every algorithm reads the graph through `reader::GraphReader`; `reader::InMemoryGraph` implements it over
//! `::shared` nodes and edges for tests, and `store_reader::StoreGraph` over the index database. `traversal`
//! ports traversal.ts (callers, callees, impact, paths), `queries` ports queries.ts (graph-level queries), and
//! `call_sites` ports call-sites.ts at 4fdda779 (#2909), and `test_code` ports test-code.ts and dead-code.ts's
//! `isTestScope` at 4fdda779. Other modules provide graph helpers and readers.

pub mod call_sites;
pub mod cobol_copybooks;
pub mod go_package;
pub mod queries;
pub mod reader;
pub mod store_reader;
pub mod symbol_lookup;
pub mod synthesized_hop;
pub mod test_code;
pub mod traversal;
pub mod type_hierarchy;
#[cfg(test)]
mod test_support;
