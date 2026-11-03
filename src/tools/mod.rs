//! Tools: each MCP tool's logic and output text. Owned by the tools lane.
//!
//! `graph` holds the graph algorithms (CodeGraph's `src/graph/`) over the `GraphReader` trait; `search` holds
//! CodeGraph's `src/search/` and the scoring of its node search; `project` is the open project a tool answers from;
//! `handlers` are the tools' answers over it, and `registry` serves them as the server's tools; `text` holds the
//! orderings and formats several tools' answers share; `disk` is the containment check for reading project files.

pub mod disk;
pub mod explore;
pub mod graph;
pub mod handlers;
pub mod project;
pub mod registry;
pub mod search;
pub mod text;
