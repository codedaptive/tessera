//! The `codegraph_orphans` tool: the functions, methods and types a branch added since the merge base of a base ref
//! and HEAD with no callers found (fork src/extensions/queries/orphans at 4fdda779). The diff source and the store reads
//! blast already shares are tool-support's `queries_shared`. The rules read the index and the files through the
//! `OrphansStore` and `OrphansIo` traits; `store` and `io` implement them over the index's read traits, git and the
//! indexed-text search, and `handlers::orphans` serves the tool. The crate also serves Xiu's `codegraph_references`,
//! `codegraph_reachable`, `codegraph_orphaned_by` and `codegraph_inline_check`
//! (`handlers::{references, reachable, orphaned_by, inline_check}`), which read the index and the files through
//! `ProjectIo`, the same reads with no diff.

pub mod freshness;
pub mod handlers;
pub mod io;
pub mod orphans;
pub mod parse;
pub mod render;
pub mod report;
pub mod store;
