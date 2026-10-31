//! Tools: each MCP tool's logic and output text. Owned by the tools lane.
//!
//! `graph` holds the graph algorithms (CodeGraph's `src/graph/`) over the `GraphReader` trait; `search` holds
//! CodeGraph's `src/search/` and the scoring of its node search.

pub mod graph;
pub mod search;
