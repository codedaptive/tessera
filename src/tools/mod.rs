//! Tools: each MCP tool's logic and output text. Owned by the tools lane.
//!
//! `graph` holds the graph algorithms (CodeGraph's `src/graph/`) over the `GraphReader` trait; `search` holds
//! CodeGraph's `src/search/` and the scoring of its node search; `project` is the open project a tool answers from;
//! `handlers` are the tools' answers over it, and `registry` serves them as the server's tools; `text` holds the
//! orderings and formats several tools' answers share; `disk` is the containment check for reading project files.
//! `grep` searches indexed files and groups hits by symbol; `queries_shared` holds the candidate-edge predicate;
//! `sensitive_path` refuses sensitive project roots and credential/configuration trees.

pub mod disk;
pub mod explore;
pub mod graph;
pub mod grep;
pub mod handlers;
pub mod project;
pub mod queries_shared;
pub mod registry;
pub mod search;
pub mod sensitive_path;
pub mod text;
