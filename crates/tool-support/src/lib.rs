//! Shared MCP tool support.
//!
//! `project` is the open project a tool answers from; `handlers` provide shared tool answers, and
//! `file_symbol_nodes` (from `handlers::node`) is re-exported at the root;
//! `registry` supports tool registration; `text` holds shared orderings and formats;
//! `queries_shared` holds the candidate-edge predicate, the diff source blast is to share with orphans and its
//! types, the blast walk's store queries, `TEST_PATH` and `BlastNode`; `checkpoint` holds the answer checkpoint and
//! its footer; `folder` tells a partial folder (a sparse working copy) and holds the texts that say so;
//! `text_search` is grep's in-process search of the indexed files, kept here so orphans can share it;
//! `completeness` judges whether a callers, impact or orphans answer may be missing edges, and prints it;
//! `tokens_saved` counts the tokens-saved estimate of an answer that replaces reading and puts its line or JSON
//! `saved` object on the answer.

pub mod checkpoint;
pub mod completeness;
pub mod folder;
pub mod handlers;
pub mod project;
pub mod queries_shared;
pub mod registry;
pub mod text;
pub mod text_search;
pub mod tokens_saved;
pub use handlers::node::file_symbol_nodes;
