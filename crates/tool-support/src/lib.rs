//! Shared MCP tool support.
//!
//! `project` is the open project a tool answers from; `handlers` provide shared tool answers;
//! `registry` supports tool registration; `text` holds shared orderings and formats;
//! `queries_shared` holds the candidate-edge predicate, the diff types blast is to share with orphans and their
//! parsers, `TEST_PATH` and `BlastNode`; `checkpoint` holds the answer checkpoint and its footer.

pub mod checkpoint;
pub mod handlers;
pub mod project;
pub mod queries_shared;
pub mod registry;
pub mod text;
