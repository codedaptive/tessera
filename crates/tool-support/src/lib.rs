//! Shared MCP tool support.
//!
//! `project` is the open project a tool answers from; `handlers` provide shared tool answers;
//! `registry` supports tool registration; `text` holds shared orderings and formats;
//! `queries_shared` holds the candidate-edge predicate; `sensitive_path` refuses sensitive project roots
//! and credential/configuration trees.

pub mod handlers;
pub mod project;
pub mod queries_shared;
pub mod registry;
pub mod sensitive_path;
pub mod text;
